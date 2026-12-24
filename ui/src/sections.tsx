import { Braces, SquareTerminal, Webhook } from "lucide-react";
import { SECTION_ICONS } from "@opusprojects/ui";

// Each section's icon: the shared ones, and this app's own.
export const ICONS = {
  ...SECTION_ICONS,
  apis: <Braces />,
  scripts: <SquareTerminal />,
  webhooks: <Webhook />,
};
