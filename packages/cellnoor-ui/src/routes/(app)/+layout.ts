import { authClient } from '#lib/auth.ts';
import { cellnoorClient, unwrap } from '#lib/client.ts';
import { redirect } from '@sveltejs/kit';
import { resolve } from '$app/paths';

export async function load({ url }) {
	const user = await requireSessionUser(url);

	const [projectList, tenxAssayList, personList, currentUser] = await Promise.all([
		cellnoorClient
			.GET('/projects', { params: { query: { order_by_field: 'name', order_by_desc: false } } })
			.then(unwrap),
		cellnoorClient.GET('/10x-assays').then(unwrap),
		cellnoorClient.GET('/people').then(unwrap),
		getCurrentUser(user.id, url)
	]);

	return {
		projects: new Map(projectList.map((p) => [p.id, p])),
		projectNames: new Map(projectList.map((p) => [p.id, p.name])),
		people: new Map(personList.map((p) => [p.id, p])),
		tenxAssays: new Map(tenxAssayList.map((a) => [a.name, a.name])),
		isStaff: currentUser.is_staff,
		canUpdatePeople: currentUser.permissions.some(
			({ resource, action }) => resource === 'person' && action === 'update'
		),
		canDeleteFeedback: currentUser.permissions.some(
			({ resource, action }) => resource === 'app_feedback' && action === 'delete'
		)
	};
}

function gotoSignin(url: URL) {
	const query = new URLSearchParams({ redirect_to: url.pathname + url.search });
	return redirect(307, `${resolve('/sign-in')}?${query}`);
}

async function requireSessionUser(url: URL) {
	const session = await authClient.getSession();

	const user = session.data?.user;

	if (!user || user === undefined) {
		return gotoSignin(url);
	}

	return user;
}

// TODO: this should actually just live in the JWT
async function getCurrentUser(userId: string, url: URL) {
	const currentUserResponse = await cellnoorClient.POST('/people/search/permissions', {
		body: { filter: { id: userId } }
	});

	const unauthorized = currentUserResponse.response.status === 401;
	const noUserFound =
		currentUserResponse.data !== undefined && currentUserResponse.data.length === 0;

	if (unauthorized || noUserFound) {
		return gotoSignin(url);
	}

	return unwrap(currentUserResponse)[0];
}
