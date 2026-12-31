// Puts the chosen coat on the page before it is painted, so every page and every visit wears it.
// A file of its own because the content security policy allows no inline code.
try {
	const coat = localStorage.getItem('coat');
	if (['midnight', 'moss', 'daylight'].includes(coat)) document.documentElement.dataset.coat = coat;
} catch {
	// Storage is blocked: the page keeps the default coat.
}
