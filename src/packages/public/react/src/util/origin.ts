export function isBlockedFileOrigin(
  forceEnabled: boolean,
  page: Pick<Location, "protocol"> | undefined = typeof location === "undefined"
    ? undefined
    : location,
) {
  return !forceEnabled && page?.protocol === "file:";
}
