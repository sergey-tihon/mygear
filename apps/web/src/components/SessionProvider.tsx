import type { ParentProps } from "solid-js";
import { createMyGearSession, SessionContext } from "../session";

export default function SessionProvider(props: ParentProps) {
  const session = createMyGearSession();
  return <SessionContext value={session}>{props.children}</SessionContext>;
}
