import { Link } from "react-router";
import {
  ListName,
  ListSoft,
  ListTable,
  LiveAge,
  type ListColumn,
} from "@opusprojects/ui";
import { HealthPill } from "@opusprojects/console";
import type { Schemas } from "../api/client";
import { useWebhooks } from "../api/queries";
import {
  hostOf,
  sentEvent,
  webhookLabels,
  webhookState,
} from "../features/webhooks/model";
import { healthWord } from "./healthWord";

type Webhook = Schemas["WebhookSummary"];

// A set of webhooks, each with where it sends, its last send and its state,
// and a link to its page: those that hear a project, or send with a
// credential. `hears` picks them from the list.
export function WebhookTable({
  hears,
  empty,
}: {
  hears: (webhook: Webhook) => boolean;
  empty: string;
}) {
  const webhooks = useWebhooks();
  const rows = (webhooks.data ?? [])
    .filter(hears)
    .sort((a, b) => a.name.localeCompare(b.name));
  const columns: ListColumn<Webhook>[] = [
    {
      key: "name",
      label: "Webhook",
      sort: (n) => n.description ?? n.name,
      filter: "text",
      // The name under the description too.
      filterBy: (n) => `${n.description ?? ""} ${n.name}`,
      role: "name",
      title: (n) => n.name,
      render: (n) => (
        <ListName
          name={n.description ?? n.name}
          id={n.name}
          link={(className, children) => (
            <Link
              className={className}
              to={`/webhooks/${encodeURIComponent(n.name)}`}
            >
              {children}
            </Link>
          )}
        />
      ),
    },
    {
      key: "destination",
      label: "Sends to",
      sort: (n) => hostOf(n.destination),
      filter: "text",
      title: (n) => n.destination,
      render: (n) => hostOf(n.destination),
    },
    {
      key: "last",
      label: "Last send",
      sort: (n) => n.last?.at,
      time: true,
      render: (n) =>
        n.last ? (
          <>
            {sentEvent(n.last.event)}, <LiveAge since={n.last.at} />
          </>
        ) : (
          <ListSoft>Never</ListSoft>
        ),
    },
    {
      key: "state",
      label: "State",
      sort: (n) => healthWord(webhookState(n), webhookLabels(n)),
      filter: "choice",
      role: "state",
      render: (n) => (
        <HealthPill state={webhookState(n)} labels={webhookLabels(n)} />
      ),
    },
  ];
  return (
    <ListTable
      columns={columns}
      rows={rows}
      rowKey={(n) => n.name}
      empty={empty}
      noun="webhooks"
    />
  );
}
