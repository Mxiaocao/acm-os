import { CaretRight, FolderSimple, Note } from "@phosphor-icons/react";
import { useMemo, useState } from "react";
import type { KnowledgeNodeDto } from "../ipc/knowledge";
import { displayPath } from "./display-path";
import "./knowledge-library.css";

type NoteEntry = { node: KnowledgeNodeDto; subfolders: string[] };
const collator = new Intl.Collator("zh-CN", { numeric: true, sensitivity: "base" });

const pathParts = (path: string) => path.split(/[\\/]+/).filter(Boolean);
const categoryName = (folder: string) => folder || "知识库根目录";

function groupNotes(nodes: KnowledgeNodeDto[], vaultPath: string, knowledgePath: string) {
  const root = pathParts(displayPath(knowledgePath)).slice(pathParts(displayPath(vaultPath)).length);
  const categories = new Map<string, NoteEntry[]>();

  for (const node of nodes) {
    const path = pathParts(node.vaultRelativePath);
    const withinRoot = root.every((part, index) => part.toLowerCase() === path[index]?.toLowerCase());
    const folders = path.slice(withinRoot ? root.length : 0, -1);
    const [category = "", ...subfolders] = folders;
    const entries = categories.get(category) ?? [];
    entries.push({ node, subfolders });
    categories.set(category, entries);
  }

  return [...categories].sort(([left], [right]) => collator.compare(categoryName(left), categoryName(right)))
    .map(([category, entries]) => ({ category, entries: entries.sort((left, right) =>
      collator.compare(left.node.displayName, right.node.displayName) ||
      collator.compare(left.node.vaultRelativePath, right.node.vaultRelativePath)
    ) }));
}

export function KnowledgeIndexList({ nodes, vaultPath, knowledgePath, selectedId, onOpen }: {
  nodes: KnowledgeNodeDto[];
  vaultPath: string;
  knowledgePath: string;
  selectedId: string | null;
  onOpen: (node: KnowledgeNodeDto) => void;
}) {
  const groups = useMemo(() => groupNotes(nodes, vaultPath, knowledgePath), [nodes, vaultPath, knowledgePath]);
  const [category, setCategory] = useState<string | null>(null);
  const selectedGroup = groups.find((group) => group.category === category);
  const visibleGroups = selectedGroup ? [selectedGroup] : groups;

  return (
    <div className="knowledge-directory">
      <div className="knowledge-directory-controls">
        <label htmlFor="knowledge-category">分类</label>
        <select id="knowledge-category" value={selectedGroup ? `folder:${selectedGroup.category}` : "all"} onChange={(event) => {
          const value = event.currentTarget.value;
          setCategory(value === "all" ? null : value.slice("folder:".length));
        }}>
          <option value="all">全部分类</option>
          {groups.map(({ category: folder, entries }) => (
            <option key={folder} value={`folder:${folder}`}>{categoryName(folder)} · {entries.length}</option>
          ))}
        </select>
        <span role="status">{selectedGroup?.entries.length ?? nodes.length} 篇笔记</span>
      </div>
      <div className="knowledge-directory-groups">
        {visibleGroups.map(({ category: folder, entries }) => {
          const titleCounts = new Map<string, number>();
          for (const { node } of entries) {
            titleCounts.set(node.displayName, (titleCounts.get(node.displayName) ?? 0) + 1);
          }
          return (
            <div className="knowledge-directory-group" key={folder}>
              <h3><FolderSimple aria-hidden="true" size={18} />{categoryName(folder)}<span>{entries.length}</span></h3>
              <ul>
                {entries.map(({ node, subfolders }) => {
                  const sameTitle = (titleCounts.get(node.displayName) ?? 0) > 1;
                  const folders = [...subfolders];
                  if (!sameTitle && folders[folders.length - 1] === node.displayName) folders.pop();
                  const context = folders.join(" / ") || (sameTitle ? "分类根目录" : "");
                  return (
                    <li key={node.knowledgeNodeId}>
                      <button aria-current={selectedId === node.knowledgeNodeId ? "true" : undefined} className="knowledge-note-row" onClick={() => onOpen(node)} type="button">
                        <Note aria-hidden="true" size={17} />
                        <span><strong>{node.displayName}</strong>{context ? <small>{context}</small> : null}</span>
                        <CaretRight aria-hidden="true" size={14} />
                      </button>
                    </li>
                  );
                })}
              </ul>
            </div>
          );
        })}
      </div>
    </div>
  );
}
