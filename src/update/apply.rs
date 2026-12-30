use super::watch::mark_notified;
use super::*;

/// Leftovers of earlier swaps whose program has exited since.
pub(super) fn sweep() {
    let names = payload::PAYLOAD.iter().map(|(n, _)| *n).chain(["Serene.exe"]);
    for t in names.flat_map(targets) {
        swap::sweep_target(&t, true);
    }
    // Settings deliberately retires the standalone updater by renaming it to .old.
    swap::sweep_target(&i18n::install::updater_exe(), !i18n::install::settings_installed());
    // a program of the versions before 0.1.5
    let _ = fs::remove_file(crate::install::bar_dir().join("oxid-settings.exe"));
    back::forget_old();
    let _ = fs::remove_dir_all(home().join("update")); // legacy fixed staging dir
    // staging dirs of updates that were cut short; ours is made later and the lock keeps others out (not `update-self-*`)
    for e in fs::read_dir(home()).into_iter().flatten().flatten() {
        if swap::is_staging_dir(&e.file_name().to_string_lossy()) {
            let _ = fs::remove_dir_all(e.path());
        }
    }
}

pub(super) fn sync_arp_version(version: &str) {
    let v = version.trim().trim_start_matches('v');
    if !v.is_empty() {
        let _ = run("reg", &["add", ARP, "/v", "DisplayVersion", "/t", "REG_SZ", "/d", v, "/f"]);
    }
}

pub(super) fn run_self_apply() -> Result<String, String> {
    let o = match Command::new(self_exe()).args(["autoupdate", "apply"]).creation_flags(0x0800_0000).output() {
        Ok(o) if back::ran(o.status.code()) => o,
        r => {
            // the new Serene.exe itself does not start: nothing else was replaced yet
            let why = r.map_or_else(|e| e.to_string(), |o| o.status.to_string());
            let bad = fs::read_to_string(version_file()).unwrap_or_default();
            return Err(format!("autoupdate apply: {why}; {}", back::launcher(bad.trim()).unwrap_or_else(|e| e)));
        }
    };
    let out = String::from_utf8_lossy(&o.stdout).trim().to_string();
    let err = String::from_utf8_lossy(&o.stderr).trim().to_string();
    if o.status.success() {
        return Ok(out);
    }
    // Older releases (such as v0.8.7) do not have `autoupdate apply` yet: fall back to `autoupdate`,
    // which runs `from_self()` once `UpdateLock` has been released.
    if o.status.code() == Some(2) || out.contains("usage:") || err.contains("usage:") {
        let fb = Command::new(self_exe()).arg("autoupdate").creation_flags(0x0800_0000).output().map_err(|e| format!("autoupdate fallback: {e}"))?;
        let fb_out = String::from_utf8_lossy(&fb.stdout).trim().to_string();
        let fb_err = String::from_utf8_lossy(&fb.stderr).trim().to_string();
        return if fb.status.success() {
            Ok(fb_out)
        } else if !fb_out.is_empty() {
            Err(fb_out)
        } else if !fb_err.is_empty() {
            Err(fb_err)
        } else {
            Err(format!("autoupdate fallback: exit {}", fb.status))
        };
    }
    if !out.is_empty() {
        Err(out)
    } else if !err.is_empty() {
        Err(err)
    } else {
        Err(format!("autoupdate apply: exit {}", o.status))
    }
}

/// The answer of `autoupdate` and `autoupdate apply` when another run holds the UpdateLock.
pub(super) fn already_running() -> String {
    t!("обновление уже выполняется", "autoupdate: already running", ar: "التحديث التلقائي: يعمل بالفعل", ja: "自動更新: 実行中です", pt: "autoupdate: já em execução", zh: "自动更新：正在运行", es: "actualización automática: ya está en ejecución", tw: "自動更新：正在執行中", uk: "автооновлення: уже виконується", de: "Auto-Update: läuft bereits", pl: "autoaktualizacja: już działa").into()
}

/// Stage 2 invoked synchronously by a freshly swapped `Serene.exe` so embedded plugins apply right away.
pub(crate) fn autoupdate_apply() -> Result<String, String> {
    // The same lock as `autoupdate`: this swaps plugin exes and writes plugins.txt, so it must not race a check.
    // Return Err on contention so a parent `run_self_apply()` does not treat a skipped Stage 2 as success.
    let Some(_lock) = UpdateLock::acquire() else {
        return Err(already_running());
    };
    let work = home().join(format!("update-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
    let r = dev_channel::run_stage2_with_dev_backup_in(
        &home(), None, || from_self(&work),
        dev_channel::persist_stable_channel_reg, dev_channel::clear_wait_baseline_reg,
    );
    let _ = fs::remove_dir_all(&work);
    sync_updater_presence(&self_exe());
    if PLUGINS.iter().any(|p| (p.installed)()) {
        let _ = dev_install::sync_watch_task();
    }
    r
}

/// `autoupdate`: one check. Each file is on its own: a failed download leaves the others updated and itself as it was.
/// Only the version explicitly approved by the user may override the scheduled update preference.
pub(crate) fn autoupdate(approved: Option<&str>) -> Result<String, String> {
    if approved.is_none() && !autoupdate_enabled() {
        return Ok(t!("автообновление отключено", "autoupdate: disabled", ar: "التحديث التلقائي: معطّل", ja: "自動更新: 無効", pt: "autoupdate: desativado", zh: "自动更新：已禁用", es: "autoupdate: desactivado", tw: "自動更新：已停用", uk: "автооновлення: вимкнено", de: "autoupdate: deaktiviert", pl: "autoaktualizacja: wyłączona").into());
    }
    let Some(lock) = UpdateLock::acquire() else {
        return Ok(already_running());
    };
    sweep();
    let work = home().join(format!("update-{}", std::process::id())); // under Program Files: a normal user cannot swap a file between check and copy
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
    let version_before = fs::read_to_string(version_file()).unwrap_or_default();
    let r = check(&work, approved);
    let swapped_self = r.as_ref().is_ok_and(|m| m.contains("Serene.exe"));
    let version_after = fs::read_to_string(version_file()).unwrap_or_default();
    if swapped_self {
        sync_arp_version(&version_after);
        back::keep(&version_before);
    }
    let _ = fs::remove_dir_all(&work);
    let applied_newer_stable = dev_channel::did_apply_newer_stable(
        i18n::install::update_channel(),
        i18n::install::dev_wait_baseline().as_deref(),
        &version_before,
        &version_after,
        swapped_self,
        r.as_ref().ok().map(String::as_str),
    );
    let transition_stable = i18n::install::read_pending_stable_entry_in(&home())
        .or_else(|| applied_newer_stable.then(|| i18n::install::PendingStable::wait(version_after.trim())));
    let plugins_pending = {
        let v = version_after.trim();
        let p_txt = fs::read_to_string(home().join("plugins.txt")).unwrap_or_default();
        let pb_txt = fs::read_to_string(i18n::install::plugins_build_file_in(&home())).unwrap_or_default();
        let marker = match &transition_stable {
            Some(p) => i18n::install::plugin_build_marker(None, &p.version),
            None => dev_channel::expected_plugin_marker(&home(), v),
        };
        transition_stable.is_some() || (!v.is_empty() && dev_channel::should_refresh_plugins(v, v, &p_txt, &pb_txt, &marker))
    };
    let stage2 = stage2_action(swapped_self, is_standalone_updater(), r.is_ok(), approved.is_some(), plugins_pending);
    let own = match stage2 {
        Stage2::Child => {
            // Release UpdateLock before invoking the newly swapped Serene.exe: its `autoupdate apply` (and legacy
            // releases like v0.8.7 that fall back to `Serene.exe autoupdate`) acquires the same mutex itself.
            drop(lock);
            dev_channel::run_stage2_with_dev_backup_in(
                &home(), transition_stable.as_ref(), run_self_apply,
                dev_channel::persist_stable_channel_reg, dev_channel::clear_wait_baseline_reg,
            )
        }
        // A failed manual check, or the standalone updater, which never overwrites plugins with its own payload.
        Stage2::Skip => Ok(String::new()),
        Stage2::InProcess => {
            // The lock stays held here: `from_self` swaps plugin exes and writes plugins.txt.
            let w2 = home().join(format!("update-self-{}", std::process::id()));
            let _ = fs::create_dir_all(&w2);
            let out = dev_channel::run_stage2_with_dev_backup_in(
                &home(), transition_stable.as_ref(), || from_self(&w2),
                dev_channel::persist_stable_channel_reg, dev_channel::clear_wait_baseline_reg,
            );
            let _ = fs::remove_dir_all(&w2);
            out
        }
    };
    for r in [&r, &own] {
        match r {
            Ok(m) if m.is_empty() => {}
            Ok(m) => log(&format!("autoupdate: {m}")),
            Err(e) => log(&tf!("autoupdate: ОШИБКА {e}", "autoupdate: ERROR {e}", ar: "التحديث التلقائي: خطأ {e}", ja: "自動更新: エラー {e}", pt: "autoupdate: ERRO {e}", zh: "autoupdate: 错误 {e}", es: "actualización automática: ERROR {e}", de: "autoupdate: FEHLER {e}", fr: "mise à jour automatique : ERREUR {e}", tr: "autoupdate: HATA {e}", tw: "autoupdate：錯誤 {e}", uk: "autoupdate: ПОМИЛКА {e}", pl: "autoaktualizacja: BŁĄD {e}")),
        }
    }
    let outcome = combine_outcomes(r, own);
    if outcome.is_ok() {
        if approved.is_some() {
            mark_notified(&tracked_version()); // the person has just updated: no popup about the same version
        }
        sync_updater_presence(&self_exe());
        save_state(None, outcome.as_deref().unwrap_or("Up to date"));
    } else if let Err(e) = &outcome {
        save_state(None, &i18n::install::friendly_update_error(e));
    }
    outcome
}

/// The Spotify widget next to the user's own files: looked at and replaced with the user's rights, never with ours. True: it was
/// replaced. None: nobody is signed in, so it is not known whether it is there.
fn update_widget(work: &Path) -> Option<Result<bool, String>> {
    const NAME: &str = "view-bar-spotify.exe";
    let Some(packed) = payload::find(NAME).filter(|_| bar_dir().join("serenebar.exe").is_file()) else { return Some(Ok(false)) };
    let (exe, tmp) = (crate::install::vbs_exe()?, work.join(NAME));
    if let Err(e) = payload::unpack(NAME, &tmp) { return Some(Err(e)); }
    i18n::launch::as_user(|| {
        let stale = needs_update(NAME, &exe, packed.sha)?;
        if stale {
            apply_targets(&tmp, std::slice::from_ref(&exe), &put)?;
        }
        Ok(stale)
    })
}

/// A release may ship Serene.exe alone (the plugins ride inside it). Once the auto-updater has put such a release in
/// (version.txt is this copy's own version), this copy replaces installed plugins that differ from the ones it carries,
/// once per version (plugins.txt). A plugin updated by hand afterwards (`update`, a dev build) is left alone.
pub(super) fn from_self(work: &Path) -> Result<String, String> {
    let own = format!("v{}", env!("CARGO_PKG_VERSION"));
    let read = |f: &str| fs::read_to_string(home().join(f)).map(|s| s.trim().to_string()).unwrap_or_default();
    let me = env::current_exe().ok().and_then(|p| p.canonicalize().ok());
    let marker = dev_channel::expected_plugin_marker(&home(), &own);
    if !dev_channel::should_refresh_plugins(&read("version.txt"), &own, &read("plugins.txt"), &read("plugins-build.txt"), &marker) || me != self_exe().canonicalize().ok() {
        return Ok(String::new());
    }
    if let Some(inst) = i18n::install::installed_dev_build() {
        let Some(emb) = dev_channel::embedded_dev_build() else {
            return Err(format!("{}: missing embedded metadata", dev_install_logic::IDENTITY_MISMATCH_ERR));
        };
        if inst.commit_sha != emb.commit_sha || inst.run_id != emb.run_id || inst.run_number != emb.run_number || inst.arch != emb.arch || emb.version != own {
            return Err(dev_install_logic::IDENTITY_MISMATCH_ERR.into());
        }
    }
    if back::can() && let Err(e) = back::all_start(work) {
        return Err(format!("{own}: {e}; {}", back::launcher(&own).unwrap_or_else(|e| e)));
    }
    let msg = engine::apply_embedded(
        work, &own, &payload::PAYLOAD.each_ref().map(|(n, p)| (*n, p.sha)), &|name, to| {
            let at = payload::PAYLOAD.iter().position(|(n, _)| *n == name).unwrap_or(0);
            i18n::install::progress::say(i18n::install::progress::Step::Install(at as u64, payload::PAYLOAD.len() as u64));
            payload::unpack(name, to)
        }, targets, &put, || update_widget(work),
        || dev_channel::write_plugin_markers_in(&home(), &own, &marker),
    )?;
    sync_arp_version(&own);
    // an update that brought Serene Link along has to let the phone in, as the installer does
    let link = bar_dir().join("serene-link.exe");
    if link.is_file() && let Err(e) = crate::install::phone_rule(Some(&link)) { log(&format!("firewall: {e}")); }
    Ok(msg)
}

