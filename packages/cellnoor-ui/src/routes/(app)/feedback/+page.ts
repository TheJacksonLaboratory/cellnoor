import { cellnoorClient, MUTABLE_DATA, unwrap } from '#lib/client.ts';

export async function load({ depends, parent }) {
	depends(MUTABLE_DATA);

	const { isStaff } = await parent();

	return { feedback: isStaff ? await cellnoorClient.GET('/app-feedback').then(unwrap) : [] };
}
