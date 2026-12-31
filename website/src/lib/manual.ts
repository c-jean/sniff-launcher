// Everything there is to know about sniff, as one searchable list.

export type Group = 'Commands' | 'Keys' | 'Questions';

export interface Entry {
	group: Group;
	title: string;
	text: string;
	/** A command that can be copied and run as it is. */
	example?: string;
}

const entry = (group: Group) => ([title, text, example]: string[]): Entry => ({ group, title, text, example });

export const manual: Entry[] = [
	...[
		['sniff', 'Pick a repository from the list.', 'sniff'],
		['sniff <name>', 'Open the matching repository, or list the matches when there are several.', 'sniff api'],
		['sniff setup', 'Choose the folders to search, interactively.', 'sniff setup'],
		['sniff add <folder>', 'Search another folder too. You can give several at once.', 'sniff add ~/projects'],
		['sniff remove <folder>', 'Stop searching in a folder.', 'sniff remove ~/projects'],
		['sniff editor <command>', 'Choose the editor, with its options if any. VS Code is the default.', 'sniff editor cursor'],
		['sniff layout <mode>', 'Show the list inline, below your prompt, or in the whole terminal.', 'sniff layout fullscreen'],
		['sniff theme <name>', 'Choose the colors: bloodhound, midnight, moss or daylight.', 'sniff theme midnight'],
		['sniff animation <on|off>', 'Keep the mascot still, or let it sniff.', 'sniff animation off'],
		['sniff config', 'Show the current settings.', 'sniff config'],
		['sniff init <shell>', 'Print the function your shell needs to change folders: powershell, bash or zsh.', 'sniff init powershell'],
	].map(entry('Commands')),
	...[
		['↑ ↓', 'Move through the list. Ctrl+K and Ctrl+J work too, and so do Ctrl+P and Ctrl+N.'],
		['Page Up, Page Down, Home, End', 'Move faster through a long list.'],
		['Enter', 'Open the repository in your editor and go to its folder.'],
		['Tab', 'Go to the folder only, without opening the editor.'],
		['Esc', 'Clear the search, then quit.'],
		['Ctrl+C', 'Quit.'],
		['Mouse', 'In full screen, scroll with the wheel and click a repository to open it.'],
		['Folder chooser', 'Space or a click marks a folder, the right and left arrows move in and out, typing filters, Enter saves and Esc cancels.'],
	].map(entry('Keys')),
	...[
		['Which systems does it run on?', 'It is developed and tested on Windows. The code supports Linux and macOS, but they are not tested yet.'],
		['What do I need to install it?', 'Git and a recent stable Rust toolchain. Cargo builds sniff on your machine.'],
		['Why add a line to my shell?', 'A program cannot change the folder of the shell that started it, so a small shell function does it. Without it, sniff still opens your editor and Tab prints the path.'],
		['What counts as a repository?', 'Any folder that contains .git, inside the folders you chose. node_modules and target are skipped, and symbolic links are not followed.'],
		['Where are my settings?', 'In config.toml, in your system configuration directory. On Windows that is %APPDATA%\\sniff. Set SNIFF_CONFIG to use another file.'],
		['Is it free?', 'Yes. sniff is open source, under the MIT license.'],
	].map(entry('Questions')),
];

/** Entries of `group` containing every word of `query`, in their original order. */
export function lookup(entries: Entry[], query: string, group?: Group): Entry[] {
	const words = query.toLowerCase().split(/\s+/).filter(Boolean);
	return entries.filter((entry) => {
		const haystack = `${entry.title} ${entry.text} ${entry.example ?? ''}`.toLowerCase();
		return (!group || entry.group === group) && words.every((word) => haystack.includes(word));
	});
}
