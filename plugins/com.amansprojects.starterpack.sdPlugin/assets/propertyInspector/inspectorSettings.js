"use strict";

// SDK writes are acknowledged by the settings read that follows them on the same socket.
globalThis.createInspectorSettings = function (send, context, timeoutMessage) {
	let pending;

	function exchange(payload, expected = {}) {
		return new Promise((resolve, reject) => {
			if (pending) return reject(Error(timeoutMessage));
			function finish(error, settings) {
				clearTimeout(timeout);
				pending = undefined;
				if (error) reject(error);
				else resolve(settings);
			}
			const timeout = setTimeout(() => finish(Error(timeoutMessage)), 4000);
			pending = { expected, finish };
			try {
				if (payload) send("setSettings", payload);
				send("getSettings");
			} catch (error) {
				finish(error);
			}
		});
	}

	return {
		read: () => exchange(),
		write: (payload, expected) => exchange(payload, expected),
		receive(message) {
			if (message.event !== "didReceiveSettings" || message.context !== context) return false;
			const settings = message.payload?.settings ?? {};
			if (pending && message.payload && Object.entries(pending.expected).every(([field, value]) => settings[field] === value)) {
				pending.finish(null, settings);
			}
			return true;
		},
		close(error) {
			pending?.finish(error);
		},
	};
};
