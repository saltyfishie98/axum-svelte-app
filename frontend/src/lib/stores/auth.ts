import { writable, derived } from 'svelte/store';

interface User {
	username: string;
	role: string;
}

let accessToken: string | null = null;
let refreshToken: string | null = null;
let refreshTimer: ReturnType<typeof setTimeout> | null = null;

export const user = writable<User | null>(null);
export const isAuthenticated = derived(user, ($user) => $user !== null);

export function getAccessToken(): string | null {
	return accessToken;
}

// Call on page load — restores session if refresh token exists
export async function init(): Promise<void> {
	const stored = sessionStorage.getItem('refresh_token');
	if (!stored) return;

	refreshToken = stored;
	await doRefresh();
}

export async function login(username: string, password: string): Promise<void> {
	const res = await fetch('/api/auth/login', {
		method: 'POST',
		headers: { 'Content-Type': 'application/json' },
		body: JSON.stringify({ username, password })
	});

	if (!res.ok) {
		const msg = await res.text();
		throw new Error(msg || 'Login failed');
	}

	const data = await res.json();
	setTokens(data.access_token, data.refresh_token, data.expires_in);
	user.set({ username: parseJwt(data.access_token).username, role: data.role });
}

export async function logout(): Promise<void> {
	if (refreshToken) {
		await fetch('/api/auth/logout', {
			method: 'POST',
			headers: {
				'Content-Type': 'application/json',
				Authorization: `Bearer ${accessToken}`
			},
			body: JSON.stringify({ refresh_token: refreshToken })
		}).catch(() => {});
	}

	clear();
}

function setTokens(access: string, refresh: string, expiresIn: number) {
	accessToken = access;
	refreshToken = refresh;
	sessionStorage.setItem('refresh_token', refresh);

	if (refreshTimer) clearTimeout(refreshTimer);
	refreshTimer = setTimeout(doRefresh, (expiresIn - 60) * 1000);
}

async function doRefresh() {
	if (!refreshToken) return;

	const res = await fetch('/api/auth/refresh', {
		method: 'POST',
		headers: { 'Content-Type': 'application/json' },
		body: JSON.stringify({ refresh_token: refreshToken })
	});

	if (!res.ok) {
		clear();
		window.location.href = '/login';
		return;
	}

	const data = await res.json();
	setTokens(data.access_token, data.refresh_token, data.expires_in);
	user.set({ username: parseJwt(data.access_token).username, role: data.role });
}

function clear() {
	accessToken = null;
	refreshToken = null;
	sessionStorage.removeItem('refresh_token');
	if (refreshTimer) clearTimeout(refreshTimer);
	user.set(null);
}

function parseJwt(token: string): any {
	const payload = token.split('.')[1];
	return JSON.parse(atob(payload));
}
