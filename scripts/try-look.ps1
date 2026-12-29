# Pictures of Start, the quick panel and a dragged icon only: the first part of try-install.ps1. For CI's throwaway Windows (branch `try`).
param([Parameter(Mandatory)][string]$Installer, [Parameter(Mandatory)][string]$Shots)
& "$PSScriptRoot\try-install.ps1" $Installer $Shots -Look
