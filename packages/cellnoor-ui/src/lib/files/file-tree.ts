import type { ChromiumDatasetParsedFileDataFileTree } from 'cellnoor-client/cellnoor-types.ts';

export type FileNode = ChromiumDatasetParsedFileDataFileTree;

export type FileLeaf = Extract<FileNode, { type: 'file' }>;

export function leaves(nodes: FileNode[]): FileLeaf[] {
	return nodes.flatMap((node) => (node.type === 'directory' ? leaves(node.children) : [node]));
}
