import { getAccessToken } from '$lib/stores/auth';

export async function apiFetch(path: string, options: RequestInit = {}): Promise<Response> {
	const token = getAccessToken();
	if (!token) {
		window.location.href = '/login';
		throw new Error('Not authenticated');
	}

	return fetch(path, {
		...options,
		headers: {
			...options.headers,
			Authorization: `Bearer ${token}`
		}
	});
}
