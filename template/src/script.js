// load darkreader.js
(function () {
	console.log("[web2app] script.js loaded");

	window.addEventListener("load", function () {
		console.log("Window is loaded");
		console.log("Loading DarkReader");
		var script = document.createElement("script");
		script.src =
			"https://cdn.jsdelivr.net/npm/darkreader@4.9.58/darkreader.min.js";
		script.onload = function () {
			console.log("DarkReader is loaded");
		};
		document.head.appendChild(script);
	});
})();

async function invoke(cmd, args = {}) {
	if (
		window.__TAURI_INTERNALS__ &&
		typeof window.__TAURI_INTERNALS__.invoke === "function"
	) {
		return window.__TAURI_INTERNALS__.invoke(cmd, args);
	}
	throw new Error("Tauri IPC is not available");
}

// listen to link clicks
document.addEventListener("click", (e) => {
	const link = e.target && e.target.closest ? e.target.closest("a[href]") : null;
	if (!link) return;

	let url;
	try {
		url = new URL(link.href);
	} catch {
		return;
	}

	if (url.protocol !== "http:" && url.protocol !== "https:") {
		return;
	}

	// check if another domain
	if (url.hostname !== window.location.hostname) {
		e.preventDefault();
		console.log("opening in default browser", link.href);
		invoke("open_browser", { url: link.href });
		return;
	}

	// if it's _blank, open in new window
	if (link.target === "_blank") {
		e.preventDefault();
		console.log("opening in new window", link.href);
		invoke("open_new_window", { url: link.href });
	}
});
