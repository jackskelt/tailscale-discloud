import { prefersReducedMotion } from "svelte/motion";

/** A duration for Svelte transitions, which the reduced motion rule in the stylesheet does not reach. */
export const ms = (duration: number) => (prefersReducedMotion.current ? 0 : duration);
