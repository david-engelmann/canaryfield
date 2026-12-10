//! Static shell completion scripts for `canaryfield`.

const BASH: &str = r#"_canaryfield() {
    local cur prev opt val opts
    COMPREPLY=()
    cur="${COMP_WORDS[COMP_CWORD]}"
    if [ "${COMP_CWORD}" -gt 0 ]; then
        prev="${COMP_WORDS[COMP_CWORD-1]}"
    else
        prev=""
    fi
    opts="-h --help -V --version --target --gate --plant --write-seed-pack --out --json --check --timeout --work-root --keep-scratch --seed --defect-class --jobs --list-seeds --list-classes --completions"

    if [[ "${cur}" == --*=* ]]; then
        opt="${cur%%=*}"
        val="${cur#*=}"
        case "${opt}" in
            --plant)
                COMPREPLY=( $(compgen -W "copy git-branches" -- "${val}") )
                return 0
                ;;
            --completions)
                COMPREPLY=( $(compgen -W "bash zsh fish powershell" -- "${val}") )
                return 0
                ;;
            --target|--out|--work-root)
                compopt -o filenames 2>/dev/null || true
                local line
                while IFS= read -r line; do
                    COMPREPLY+=("${line}")
                done < <(compgen -d -- "${val}")
                return 0
                ;;
            --write-seed-pack)
                compopt -o filenames 2>/dev/null || true
                local line
                while IFS= read -r line; do
                    COMPREPLY+=("${line}")
                done < <(compgen -f -- "${val}")
                return 0
                ;;
        esac
    fi

    if [[ "${prev}" == "=" && "${COMP_CWORD}" -ge 2 ]]; then
        opt="${COMP_WORDS[COMP_CWORD-2]}"
        case "${opt}" in
            --plant)
                COMPREPLY=( $(compgen -W "copy git-branches" -- "${cur}") )
                return 0
                ;;
            --completions)
                COMPREPLY=( $(compgen -W "bash zsh fish powershell" -- "${cur}") )
                return 0
                ;;
        esac
    fi

    case "${prev}" in
        --target|--out|--work-root)
            compopt -o filenames 2>/dev/null || true
            local line
            while IFS= read -r line; do
                COMPREPLY+=("${line}")
            done < <(compgen -d -- "${cur}")
            return 0
            ;;
        --write-seed-pack)
            compopt -o filenames 2>/dev/null || true
            local line
            while IFS= read -r line; do
                COMPREPLY+=("${line}")
            done < <(compgen -f -- "${cur}")
            return 0
            ;;
        --plant)
            COMPREPLY=( $(compgen -W "copy git-branches" -- "${cur}") )
            return 0
            ;;
        --completions)
            COMPREPLY=( $(compgen -W "bash zsh fish powershell" -- "${cur}") )
            return 0
            ;;
        --gate|--timeout|--seed|--defect-class|--jobs)
            return 0
            ;;
    esac

    if [[ "${cur}" == -* ]]; then
        COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
        return 0
    fi
}
complete -F _canaryfield canaryfield
"#;

const ZSH: &str = r#"#compdef canaryfield

_canaryfield() {
    _arguments -s \
        '(-h --help)'{-h,--help}'[Show help message and exit]' \
        '(-V --version)'{-V,--version}'[Show version number and exit]' \
        '--target=[Target tree to copy and plant into]:directory:_files -/' \
        '*--gate=[Named gate command NAME=COMMAND]:gate:' \
        '--plant=[Planting mode]:mode:(copy git-branches)' \
        '--write-seed-pack=[Write seed pack JSON to PATH and exit]:file:_files' \
        '--out=[Directory to write catch-table.txt and catch-table.json into]:directory:_files -/' \
        '--json[Print JSON report to stdout]' \
        '--check[Exit 1 when any gate fails baseline or any seed is waved-through, gate-broken, or timed-out]' \
        '--timeout=[Per gate run timeout in seconds]:seconds:' \
        '--work-root=[Scratch directory root]:directory:_files -/' \
        '--keep-scratch[Keep scratch copies after the run]' \
        '*--seed=[Restrict evaluation to specific seed ID]:seed:' \
        '*--defect-class=[Restrict evaluation to specific defect class]:class:' \
        '--jobs=[Parallel worker count in copy mode]:jobs:' \
        '--list-seeds[Print all registered seeds and exit]' \
        '--list-classes[Print defect classes with seed counts and exit]' \
        '--completions=[Print shell completion script]:shell:(bash zsh fish powershell)'
}

_canaryfield "$@"
"#;

const FISH: &str = r#"complete -c canaryfield -s h -l help -d 'Show help message and exit'
complete -c canaryfield -s V -l version -d 'Show version number and exit'
complete -c canaryfield -l target -x -a '(__fish_complete_directories)' -d 'Target tree to copy and plant into'
complete -c canaryfield -l gate -r -d 'Named gate command NAME=COMMAND'
complete -c canaryfield -l plant -x -a 'copy git-branches' -d 'Planting mode'
complete -c canaryfield -l write-seed-pack -r -F -d 'Write seed pack JSON to PATH and exit'
complete -c canaryfield -l out -x -a '(__fish_complete_directories)' -d 'Directory for catch-table outputs'
complete -c canaryfield -l json -d 'Print JSON report to stdout'
complete -c canaryfield -l check -d 'Exit 1 on baseline failure or waved-through, gate-broken, or timed-out cell'
complete -c canaryfield -l timeout -r -d 'Per gate run timeout in seconds'
complete -c canaryfield -l work-root -x -a '(__fish_complete_directories)' -d 'Scratch directory root'
complete -c canaryfield -l keep-scratch -d 'Keep scratch copies after the run'
complete -c canaryfield -l seed -r -d 'Restrict evaluation to specific seed ID'
complete -c canaryfield -l defect-class -r -d 'Restrict evaluation to specific defect class'
complete -c canaryfield -l jobs -r -d 'Parallel worker count in copy mode'
complete -c canaryfield -l list-seeds -d 'Print all registered seeds and exit'
complete -c canaryfield -l list-classes -d 'Print defect classes with seed counts and exit'
complete -c canaryfield -l completions -x -a 'bash zsh fish powershell' -d 'Print shell completion script'
"#;

const POWERSHELL: &str = r#"Register-ArgumentCompleter -Native -CommandName canaryfield -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)
    $elements = $commandAst.CommandElements
    $prev = $null
    if ($elements.Count -ge 2) {
        $last = $elements[$elements.Count - 1].Extent.Text
        if ($last -eq $wordToComplete -and $elements.Count -ge 2) {
            $prev = $elements[$elements.Count - 2].Extent.Text
        } else {
            $prev = $last
        }
    }
    if ($prev -eq '--completions' -or $wordToComplete -like '--completions=*') {
        $prefix = if ($wordToComplete -like '--completions=*') { '--completions=' } else { '' }
        $val = if ($prefix) { $wordToComplete.Substring($prefix.Length) } else { $wordToComplete }
        foreach ($s in @('bash', 'zsh', 'fish', 'powershell')) {
            if ($s -like "$val*") {
                $out = "$prefix$s"
                [System.Management.Automation.CompletionResult]::new($out, $s, 'ParameterValue', $s)
            }
        }
        return
    }
    if ($prev -eq '--plant' -or $wordToComplete -like '--plant=*') {
        $prefix = if ($wordToComplete -like '--plant=*') { '--plant=' } else { '' }
        $val = if ($prefix) { $wordToComplete.Substring($prefix.Length) } else { $wordToComplete }
        foreach ($m in @('copy', 'git-branches')) {
            if ($m -like "$val*") {
                $out = "$prefix$m"
                [System.Management.Automation.CompletionResult]::new($out, $m, 'ParameterValue', $m)
            }
        }
        return
    }
    $flags = @(
        '-h', '--help', '-V', '--version', '--target', '--gate', '--plant',
        '--write-seed-pack', '--out', '--json', '--check', '--timeout',
        '--work-root', '--keep-scratch', '--seed', '--defect-class',
        '--jobs', '--list-seeds', '--list-classes', '--completions'
    )
    foreach ($flag in $flags) {
        if ($flag -like "$wordToComplete*") {
            [System.Management.Automation.CompletionResult]::new($flag, $flag, 'ParameterName', $flag)
        }
    }
}
"#;

pub fn script(shell: &str) -> Option<&'static str> {
    match shell {
        "bash" => Some(BASH),
        "zsh" => Some(ZSH),
        "fish" => Some(FISH),
        "powershell" => Some(POWERSHELL),
        _ => None,
    }
}
