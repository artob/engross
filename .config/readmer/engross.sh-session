$ engross
Engross converts Markdown into legal PDFs

Usage: engross [OPTIONS] [INPUT]

Arguments:
  [INPUT]  The Markdown file to convert

Options:
      --color <COLOR>      Set the color output mode [default: auto] [possible values: auto, always,
                           never]
  -d, --debug              Enable debugging output
      --license            Show license information
  -v, --verbose...         Enable verbose output (may be repeated for more verbosity)
  -V, --version            Print version information
  -o, --output <OUTPUT>    The PDF file to write [default: the input file with a .pdf extension]
      --check              List the open placeholders without writing a PDF, and fail if any is open
      --fill <FILE>        A YAML file of values to fill in placeholders with, such as `date of
                           signing: December 31, 2026` [env: ENGROSS_FILL=]
      --set <NAME=VALUE>   A value to fill in a placeholder with, over any that --fill gives, such
                           as `--set "date of signing=December 31, 2026"`
      --sign <NAME>        Sign the document for this party, as the "Name:" of its signature block
                           gives it
      --date <YYYY-MM-DD>  The date of signing [default: today, in the local time zone] [env:
                           ENGROSS_DATE=]
      --author <NAME>      The author of the document, for the PDF's metadata [default: none] [env:
                           ENGROSS_AUTHOR=]
      --font <NAME>        The font to set the document in [default: Times New Roman, or else the
                           bundled Liberation Serif] [env: ENGROSS_FONT=]
  -h, --help               Print help (see more with '--help')
