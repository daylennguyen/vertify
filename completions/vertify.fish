# Print an optspec for argparse to handle cmd's options that are independent of any subcommand.
function __fish_vertify_global_optspecs
    string join \n output-dir= suffix= completions= t/to= f/fill= size= color= blur= fast preset= crf= y/overwrite dry-run ffmpeg-arg= audio-mode= audio-bitrate= map-metadata start= duration= json-plan loglevel= no-faststart open h/help V/version
end

function __fish_vertify_needs_command
    # Figure out if the current invocation already has a command.
    set -l cmd (commandline -opc)
    set -e cmd[1]
    argparse -s (__fish_vertify_global_optspecs) -- $cmd 2>/dev/null
    or return
    if set -q argv[1]
        # Also print the command, so this can be used to figure out what it is.
        echo $argv[1]
        return 1
    end
    return 0
end

function __fish_vertify_using_subcommand
    set -l cmd (__fish_vertify_needs_command)
    test -z "$cmd"
    and return 1
    contains -- $cmd[1] $argv
end

complete -c vertify -n "__fish_vertify_needs_command" -l output-dir -d 'Output directory used when OUTPUT is omitted' -r -F
complete -c vertify -n "__fish_vertify_needs_command" -l suffix -d 'Extra suffix for auto-generated output filenames' -r
complete -c vertify -n "__fish_vertify_needs_command" -l completions -d 'Generate shell completions and exit (bash, zsh, fish, powershell, elvish)' -r -f -a "bash\t''
elvish\t''
fish\t''
powershell\t''
zsh\t''"
complete -c vertify -n "__fish_vertify_needs_command" -s t -l to -d 'Target aspect ratio (auto = flip the input\'s orientation)' -r -f -a "auto\t''
9:16\t''
16:9\t''"
complete -c vertify -n "__fish_vertify_needs_command" -s f -l fill -d 'How to fill the empty space around the video' -r -f -a "blur\t''
color\t''"
complete -c vertify -n "__fish_vertify_needs_command" -l size -d 'Length of the output\'s long edge in pixels (1920 = 1080p-class)' -r
complete -c vertify -n "__fish_vertify_needs_command" -l color -d 'Solid fill color (only used with --fill color), e.g. black, white, #101010' -r
complete -c vertify -n "__fish_vertify_needs_command" -l blur -d 'Blur strength (only used with --fill blur)' -r
complete -c vertify -n "__fish_vertify_needs_command" -l preset -d 'x264 preset (overrides --fast), e.g. veryfast, medium, slow' -r -f -a "ultrafast\t''
superfast\t''
veryfast\t''
faster\t''
fast\t''
medium\t''
slow\t''
slower\t''
veryslow\t''
placebo\t''"
complete -c vertify -n "__fish_vertify_needs_command" -l crf -d 'x264 CRF quality (lower = better, 18-28 is sane)' -r
complete -c vertify -n "__fish_vertify_needs_command" -l ffmpeg-arg -d 'Extra ffmpeg argument (repeatable)' -r
complete -c vertify -n "__fish_vertify_needs_command" -l audio-mode -d 'Audio handling mode' -r -f -a "copy\t''
aac\t''
none\t''"
complete -c vertify -n "__fish_vertify_needs_command" -l audio-bitrate -d 'AAC bitrate used by --audio-mode aac (and copy fallback), e.g. 192k' -r
complete -c vertify -n "__fish_vertify_needs_command" -l start -d 'Input seek time (ffmpeg format), e.g. 00:00:03.5' -r
complete -c vertify -n "__fish_vertify_needs_command" -l duration -d 'Output duration (ffmpeg format), e.g. 12 or 00:00:12' -r
complete -c vertify -n "__fish_vertify_needs_command" -l loglevel -d 'ffmpeg log level' -r -f -a "quiet\t''
error\t''
warning\t''
info\t''"
complete -c vertify -n "__fish_vertify_needs_command" -l fast -d 'Encode as fast as possible (larger file, lower quality-per-bit)'
complete -c vertify -n "__fish_vertify_needs_command" -s y -l overwrite -d 'Overwrite the output file if it exists'
complete -c vertify -n "__fish_vertify_needs_command" -l dry-run -d 'Print the ffmpeg command instead of running it'
complete -c vertify -n "__fish_vertify_needs_command" -l map-metadata -d 'Copy source metadata to the output'
complete -c vertify -n "__fish_vertify_needs_command" -l json-plan -d 'Print conversion plan as JSON and exit'
complete -c vertify -n "__fish_vertify_needs_command" -l no-faststart -d 'Disable +faststart on output MP4'
complete -c vertify -n "__fish_vertify_needs_command" -l open -d 'Open output file after successful encode'
complete -c vertify -n "__fish_vertify_needs_command" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c vertify -n "__fish_vertify_needs_command" -s V -l version -d 'Print version'
complete -c vertify -n "__fish_vertify_needs_command" -a "update" -d 'Check for and apply the latest vertify release'
complete -c vertify -n "__fish_vertify_needs_command" -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c vertify -n "__fish_vertify_using_subcommand update" -l check -d 'Only check whether an update is available; do not download or replace'
complete -c vertify -n "__fish_vertify_using_subcommand update" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c vertify -n "__fish_vertify_using_subcommand help; and not __fish_seen_subcommand_from update help" -f -a "update" -d 'Check for and apply the latest vertify release'
complete -c vertify -n "__fish_vertify_using_subcommand help; and not __fish_seen_subcommand_from update help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
