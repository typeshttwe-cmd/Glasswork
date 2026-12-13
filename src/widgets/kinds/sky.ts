/** A sky gradient for a weather icon name. */
export function skyFor(icon: string | undefined): string {
  const i = icon ?? "";
  if (i.includes("moon")) return "linear-gradient(165deg, #1b2350, #0b0f2a)";
  if (i === "sun") return "linear-gradient(165deg, #3b8cf0, #1f62c9)";
  if (i.includes("storm")) return "linear-gradient(165deg, #3a4256, #1c2030)";
  if (i.includes("rain") || i.includes("drizzle")) return "linear-gradient(165deg, #4f6a8a, #2c3d55)";
  if (i.includes("snow") || i.includes("sleet")) return "linear-gradient(165deg, #8ea3c0, #5d7290)";
  if (i.includes("fog")) return "linear-gradient(165deg, #7d8696, #525a68)";
  return "linear-gradient(165deg, #5a8bd0, #36609e)";
}
