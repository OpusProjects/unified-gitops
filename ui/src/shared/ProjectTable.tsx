import { Link } from "react-router";
import {
  ListName,
  ListSoft,
  ListTable,
  LiveAge,
  type ListColumn,
} from "@opusprojects/ui";
import { HealthPill, PROJECT_LABELS, taskHealth } from "@opusprojects/console";
import type { Schemas } from "../api/client";
import { useProjects } from "../api/queries";
import { healthWord } from "./healthWord";

// A set of projects by name, each with its last pull and its state, and a
// link to its page: a credential's (it pulls with it), a webhook's (it hears
// it). Names the API does not list still get a row.
export function ProjectTable({
  names,
  empty,
}: {
  names: string[];
  empty: string;
}) {
  const projects = useProjects();
  const byName = new Map((projects.data ?? []).map((p) => [p.name, p]));
  type Row = { name: string; project?: Schemas["ProjectInfo"] };
  const rows: Row[] = [...names]
    .sort()
    .map((name) => ({ name, project: byName.get(name) }));
  const none = <ListSoft>–</ListSoft>;
  const columns: ListColumn<Row>[] = [
    {
      key: "name",
      label: "Project",
      sort: (r) => r.project?.description ?? r.name,
      filter: "text",
      // The name under the description too.
      filterBy: (r) => `${r.project?.description ?? ""} ${r.name}`,
      role: "name",
      title: (r) => r.name,
      render: (r) => (
        <ListName
          name={r.project?.description ?? r.name}
          id={r.name}
          link={(className, children) => (
            <Link
              className={className}
              to={`/projects/${encodeURIComponent(r.name)}`}
            >
              {children}
            </Link>
          )}
        />
      ),
    },
    {
      key: "pulled",
      label: "Last pull",
      // An age: the greater, the older.
      sort: (r) => {
        const age = r.project?.sync_health?.last_success_age_seconds;
        return age != null ? -age : null;
      },
      time: true,
      render: (r) =>
        r.project ? (
          <LiveAge
            seconds={r.project.sync_health?.last_success_age_seconds}
            at={projects.dataUpdatedAt}
          />
        ) : (
          none
        ),
    },
    {
      key: "status",
      label: "Status",
      sort: (r) =>
        r.project &&
        healthWord(taskHealth(r.project.sync_health), PROJECT_LABELS),
      filter: "choice",
      role: "state",
      render: (r) =>
        r.project ? (
          <HealthPill
            state={taskHealth(r.project.sync_health)}
            labels={PROJECT_LABELS}
          />
        ) : (
          none
        ),
    },
  ];
  return (
    <ListTable
      columns={columns}
      rows={rows}
      rowKey={(r) => r.name}
      // `projects: all` names none until the list arrives: not "none" yet.
      empty={projects.isPending ? "Loading projects…" : empty}
      noun="projects"
    />
  );
}
