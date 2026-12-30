package dev.serene.phone

import android.content.Context

/** Only the full app reads notifications and can answer them. */
object Replies { fun send(c: Context, key: String, text: String) {} }
