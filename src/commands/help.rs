pub fn help_cmd() {
    println!(
        "\
ogsrch - ogsrch - one simple command in place of find, grep, cat, touch and rm

Usage:
  ogsrch -s <path> <name> [--all]    Search files and folders by name
  ogsrch -g <path> <text> [--all]    Search for text inside files
  ogsrch -r <file>                   Read a file
  ogsrch -c <file> <text>            Create a file
  ogsrch -d <file>                   Delete a file permanently

Options:
  --all            Include hidden and ignored folders
  -h, --help       Show this help
  -V, --version    Show the version"
    );
}
