/**
 * How this extension shows something the design has and the API does not serve yet: visible, but
 * disabled, with a small "Soon" badge and a short title (hover text) saying what it waits for.
 * Use these and nothing else; hide a thing instead when leaving it out would not confuse.
 * `todo.md` lists every use and what unblocks it.
 */
import { Badge, Button, DocCard, DocFigure, type FlowStage } from "@zerpto/ui";
import { useHost } from "../host";

/** The small "Soon" pill. */
export function SoonBadge() {
  const { t } = useHost();
  return <Badge className="shrink-0">{t.soon.badge}</Badge>;
}

/**
 * A link or button that leads somewhere not available yet (another service's page, a download):
 * looks like a secondary button, cannot be used. `hint` says why, in a tooltip.
 */
export function SoonButton({
  children,
  hint,
  icon: Icon,
}: {
  children: React.ReactNode;
  hint: string;
  icon?: React.ComponentType<React.SVGProps<SVGSVGElement>>;
}) {
  return (
    // A disabled button shows no tooltip in some browsers: the span carries it.
    <span title={hint} className="inline-flex">
      <Button variant="secondary" disabled aria-label={hint}>
        {Icon && <Icon aria-hidden="true" className="size-4" />}
        {children}
        <SoonBadge />
      </Button>
    </span>
  );
}

/** A figure of the header whose number another service has to provide. */
export function SoonFigure({ label, hint }: { label: string; hint: string }) {
  return (
    <span title={hint} className="block min-w-0 opacity-70">
      <DocFigure label={label} value="—" note={<SoonBadge />} />
    </span>
  );
}

/** A card of the page that waits for data nobody serves yet: its heading, the badge and a note. */
export function SoonCard({ title, note }: { title: string; note: string }) {
  return (
    <DocCard title={title} actions={<SoonBadge />}>
      <p className="py-1 text-sm text-zinc-500 dark:text-zinc-400">{note}</p>
    </DocCard>
  );
}

/**
 * A step of the flow bar that belongs to another service: dimmed, goes nowhere, carries the badge
 * and a tooltip. `FlowStage.label` is typed as text but the bar renders it as a child, so the label
 * is a node here (a candidate for `@zerpto/ui`: a `soon` flag on `FlowStage`).
 */
export function soonStage(
  stage: Pick<FlowStage, "key" | "icon"> & { label: string; hint: string },
  badge: string,
): FlowStage {
  const label = (
    <span title={stage.hint} className="inline-flex items-center gap-1.5">
      {stage.label}
      <Badge className="shrink-0">{badge}</Badge>
    </span>
  );
  return {
    key: stage.key,
    icon: stage.icon,
    label: label as unknown as string,
    state: "none",
    unavailable: true,
    documents: [],
  };
}
