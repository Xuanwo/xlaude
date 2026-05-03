use anyhow::Result;
use clap_complete::Shell;

pub fn handle_completions(shell: Shell) -> Result<()> {
    match shell {
        Shell::Bash => print_bash_completions(),
        Shell::Zsh => print_zsh_completions(),
        Shell::Fish => print_fish_completions(),
        Shell::PowerShell => print_powershell_completions(),
        _ => {
            eprintln!("Unsupported shell: {:?}", shell);
            eprintln!("Supported shells: bash, zsh, fish, powershell");
        }
    }
    Ok(())
}

fn print_bash_completions() {
    println!(
        r#"#!/bin/bash

_xlaude() {{
    local cur prev words cword
    if type _init_completion &>/dev/null; then
        _init_completion || return
    else
        # Fallback for older bash-completion
        COMPREPLY=()
        cur="${{COMP_WORDS[COMP_CWORD]}}"
        prev="${{COMP_WORDS[COMP_CWORD-1]}}"
        words=("${{COMP_WORDS[@]}}")
        cword=$COMP_CWORD
    fi

    # Main commands
    local commands="create open delete add rename list clean dir completions"

    # Complete main commands
    if [[ $cword -eq 1 ]]; then
        COMPREPLY=($(compgen -W "$commands" -- "$cur"))
        return
    fi

    # Complete subcommand arguments
    case "${{words[1]}}" in
        open|dir|delete)
            if [[ $cword -eq 2 ]]; then
                # Get worktree names for completion
                local worktrees=$(xlaude complete-worktrees 2>/dev/null)
                COMPREPLY=($(compgen -W "$worktrees" -- "$cur"))
            fi
            ;;
        rename)
            if [[ $cword -eq 2 ]]; then
                # Complete first argument (old name)
                local worktrees=$(xlaude complete-worktrees 2>/dev/null)
                COMPREPLY=($(compgen -W "$worktrees" -- "$cur"))
            fi
            ;;
        completions)
            if [[ $cword -eq 2 ]]; then
                COMPREPLY=($(compgen -W "bash zsh fish powershell" -- "$cur"))
            fi
            ;;
    esac
}}

complete -F _xlaude xlaude
"#
    );
}

fn print_zsh_completions() {
    println!(
        r#"#compdef xlaude

_xlaude() {{
    local -a commands
    commands=(
        'create:Create a new git worktree'
        'open:Open an existing worktree and launch Claude'
        'delete:Delete a worktree and clean up'
        'add:Add current worktree to xlaude management'
        'rename:Rename a worktree'
        'list:List all active Claude instances'
        'clean:Clean up invalid worktrees from state'
        'dir:Get the directory path of a worktree'
        'completions:Generate shell completions'
    )

    # Main command completion
    if (( CURRENT == 2 )); then
        _describe 'command' commands
        return
    fi

    # Subcommand argument completion
    case "${{words[2]}}" in
        open|dir|delete)
            if (( CURRENT == 3 )); then
                _xlaude_worktrees
            fi
            ;;
        rename)
            if (( CURRENT == 3 )); then
                _xlaude_worktrees
            elif (( CURRENT == 4 )); then
                _message "new name"
            fi
            ;;
        create|add)
            if (( CURRENT == 3 )); then
                _message "worktree name"
            fi
            ;;
        completions)
            if (( CURRENT == 3 )); then
                local -a shells
                shells=(bash zsh fish powershell)
                _describe 'shell' shells
            fi
            ;;
    esac
}}

_xlaude_worktrees() {{
    local -a worktrees
    local IFS=$'\n'
    
    # Get detailed worktree information (sorted by repo, then by name)
    local worktree_data
    worktree_data=($(xlaude complete-worktrees --format=detailed 2>/dev/null))
    
    if [[ -n "$worktree_data" ]]; then
        for line in $worktree_data; do
            # Parse tab-separated values: name<TAB>repo<TAB>path<TAB>sessions
            local name=$(echo "$line" | cut -f1)
            local repo=$(echo "$line" | cut -f2)
            local sessions=$(echo "$line" | cut -f4)
            
            # Add worktree with clear repo marker and session info
            worktrees+=("$name:[$repo] $sessions")
        done
        
        # Use _describe for better presentation
        # -V flag preserves the order (no sorting)
        if (( ${{#worktrees[@]}} > 0 )); then
            _describe -V -t worktrees 'worktree' worktrees
        fi
    else
        # Fallback to simple completion
        local simple_worktrees
        simple_worktrees=($(xlaude complete-worktrees 2>/dev/null))
        if [[ -n "$simple_worktrees" ]]; then
            compadd -a simple_worktrees
        fi
    fi
}}

_xlaude "$@"
"#
    );
}

fn print_fish_completions() {
    println!(
        r#"# Fish completion for xlaude

# Disable file completions by default
complete -c xlaude -f

# Main commands
complete -c xlaude -n "__fish_use_subcommand" -a create -d "Create a new git worktree"
complete -c xlaude -n "__fish_use_subcommand" -a open -d "Open an existing worktree and launch Claude"
complete -c xlaude -n "__fish_use_subcommand" -a delete -d "Delete a worktree and clean up"
complete -c xlaude -n "__fish_use_subcommand" -a add -d "Add current worktree to xlaude management"
complete -c xlaude -n "__fish_use_subcommand" -a rename -d "Rename a worktree"
complete -c xlaude -n "__fish_use_subcommand" -a list -d "List all active Claude instances"
complete -c xlaude -n "__fish_use_subcommand" -a clean -d "Clean up invalid worktrees from state"
complete -c xlaude -n "__fish_use_subcommand" -a dir -d "Get the directory path of a worktree"
complete -c xlaude -n "__fish_use_subcommand" -a completions -d "Generate shell completions"

# Function to get worktree completions with repo markers
function __xlaude_worktrees
    xlaude complete-worktrees --format=detailed 2>/dev/null | while read -l line
        # Split tab-separated values: name<TAB>repo<TAB>path<TAB>sessions
        set -l parts (string split \t $line)
        if test (count $parts) -ge 4
            set -l name $parts[1]
            set -l repo $parts[2]
            set -l sessions $parts[4]
            echo "$name\t[$repo] $sessions"
        end
    end
end

# Simple worktree names (fallback)
function __xlaude_worktrees_simple
    xlaude complete-worktrees 2>/dev/null
end

# Worktree completions for commands
complete -c xlaude -n "__fish_seen_subcommand_from open dir delete" -a "(__xlaude_worktrees)"
complete -c xlaude -n "__fish_seen_subcommand_from rename" -n "not __fish_seen_argument_from (__xlaude_worktrees_simple)" -a "(__xlaude_worktrees)"

# Shell completions for completions command
complete -c xlaude -n "__fish_seen_subcommand_from completions" -a "bash zsh fish powershell"
"#
    );
}

fn print_powershell_completions() {
    println!(
        r#"# PowerShell completion for xlaude
#
# Install:
#   xlaude completions powershell | Out-String | Invoke-Expression
#
# Persist (recommended) — append to your $PROFILE:
#   xlaude completions powershell > $HOME\.xlaude-completions.ps1
#   Add-Content $PROFILE.CurrentUserAllHosts '. $HOME\.xlaude-completions.ps1'

Register-ArgumentCompleter -Native -CommandName xlaude -ScriptBlock {{
    param($wordToComplete, $commandAst, $cursorPosition)

    $elements  = $commandAst.CommandElements
    $cmdIndex  = if ($wordToComplete) {{ $elements.Count - 1 }} else {{ $elements.Count }}

    # Top-level subcommands. Keep this in sync with the Bash/Zsh/Fish completers
    # and the `Commands` enum in src/main.rs.
    $topCmds = @(
        'create', 'checkout', 'open', 'delete', 'add', 'rename',
        'list', 'clean', 'dir', 'completions', 'dashboard', 'config', 'help'
    )

    if ($cmdIndex -le 1) {{
        $topCmds |
            Where-Object {{ $_ -like "$wordToComplete*" }} |
            ForEach-Object {{
                [System.Management.Automation.CompletionResult]::new(
                    $_, $_, 'ParameterValue', $_)
            }}
        return
    }}

    $subcmd = $elements[1].Value
    switch ($subcmd) {{
        {{ $_ -in 'open', 'dir', 'delete', 'rename', 'checkout' }} {{
            # Prefer detailed format (name<TAB>repo<TAB>path<TAB>sessions) for richer tooltip.
            $detailed = & xlaude complete-worktrees --format=detailed 2>$null
            if ($LASTEXITCODE -eq 0 -and $detailed) {{
                $detailed -split '\r?\n' |
                    Where-Object {{ $_ }} |
                    ForEach-Object {{
                        $parts    = $_ -split "`t"
                        $name     = $parts[0]
                        $repo     = if ($parts.Length -gt 1) {{ $parts[1] }} else {{ '' }}
                        $sessions = if ($parts.Length -gt 3) {{ $parts[3] }} else {{ '' }}
                        if ($name -like "$wordToComplete*") {{
                            $tooltip = if ($repo) {{ ("[{{0}}] {{1}}" -f $repo, $sessions).Trim() }} else {{ $name }}
                            [System.Management.Automation.CompletionResult]::new(
                                $name, $name, 'ParameterValue', $tooltip)
                        }}
                    }}
            }} else {{
                # Fallback to simple list.
                $names = & xlaude complete-worktrees 2>$null
                if ($LASTEXITCODE -eq 0 -and $names) {{
                    $names -split '\r?\n' |
                        Where-Object {{ $_ -and ($_ -like "$wordToComplete*") }} |
                        ForEach-Object {{
                            [System.Management.Automation.CompletionResult]::new(
                                $_, $_, 'ParameterValue', "worktree: $_")
                        }}
                }}
            }}
            return
        }}
        'completions' {{
            'bash', 'zsh', 'fish', 'powershell' |
                Where-Object {{ $_ -like "$wordToComplete*" }} |
                ForEach-Object {{
                    [System.Management.Automation.CompletionResult]::new(
                        $_, $_, 'ParameterValue', "shell: $_")
                }}
            return
        }}
    }}
}}
"#
    );
}
