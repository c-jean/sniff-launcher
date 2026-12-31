// Made-up repositories for the demo, most recent first.
export const repositories = [
	['payments-api', 'feature/refunds', 'shop', 'today', 'commit: add partial refunds'],
	['storefront', 'main', 'shop', '1d ago', 'pull: fast-forward'],
	['design-system', 'release/2.4', 'shop', '3d ago', 'checkout: moving from main to release/2.4'],
	['mobile-app', 'fix/deep-links', 'clients', '6d ago', 'commit: handle universal links'],
	['payments-api-hotfix', 'hotfix/rounding', 'shop', '9d ago', 'commit: round per line'],
	['data-pipeline', 'develop', 'clients', '24d ago', 'merge develop'],
	['dotfiles', 'main', '', '2mo ago', 'commit: tidy zsh aliases'],
	['api-playground', 'spike/grpc', 'labs', '6mo ago', 'commit: try streaming'],
	['advent-of-code', 'main', 'labs', '1y ago', 'commit: day 25'],
].map(([name, branch, parent, when, action]) => ({
	name,
	branch,
	folder: parent ? `~\\code\\${parent}` : '~\\code',
	when,
	action,
}));
