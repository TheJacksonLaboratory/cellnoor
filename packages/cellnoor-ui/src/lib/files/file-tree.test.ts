import { expect, test } from 'bun:test';
import { leaves, type FileNode } from './file-tree.ts';

const file = (path: string) =>
	({
		type: 'file',
		name: path.split('/').at(-1),
		path,
		raw_file_link: `/files/${path}`
	}) as FileNode;

test('leaves lists every file, depth first, in tree order', () => {
	const tree: FileNode[] = [
		{
			type: 'directory',
			name: 'outs',
			path: 'outs',
			children: [
				{ type: 'directory', name: 'empty', path: 'outs/empty', children: [] },
				file('outs/metrics.csv')
			]
		} as FileNode,
		file('web_summary.html')
	];

	expect(leaves(tree).map((f) => f.path)).toEqual(['outs/metrics.csv', 'web_summary.html']);
});
