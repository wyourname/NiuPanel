const channels = (hex: string) =>
  [1, 3, 5].map((offset) => Number.parseInt(hex.slice(offset, offset + 2), 16));

export const mixColor = (from: string, to: string, ratio: number) => {
  const target = channels(to);
  return `#${channels(from)
    .map((value, index) =>
      Math.round(value + (target[index] - value) * ratio)
        .toString(16)
        .padStart(2, "0"),
    )
    .join("")}`;
};

const luminance = (hex: string) =>
  channels(hex).reduce((total, value, index) => {
    const channel = value / 255;
    return (
      total +
      (channel <= 0.04045
        ? channel / 12.92
        : ((channel + 0.055) / 1.055) ** 2.4) *
        [0.2126, 0.7152, 0.0722][index]
    );
  }, 0);

const contrast = (a: string, b: string) => {
  const values = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (values[0] + 0.05) / (values[1] + 0.05);
};

const foregroundOn = (background: string) =>
  contrast("#ffffff", background) >= contrast("#000000", background)
    ? "#ffffff"
    : "#000000";

const readableColor = (color: string, background: string) => {
  const destination = foregroundOn(background);
  let readable = color;
  for (
    let step = 1;
    contrast(readable, background) < 4.5 && step <= 10;
    step += 1
  )
    readable = mixColor(color, destination, step / 10);
  return readable;
};

export const primaryVariables = (
  color: string,
  dark = false,
  background = dark ? "#15181e" : "#ffffff",
) => {
  const foreground = foregroundOn(color);
  const destination = foregroundOn(background);
  const readable = readableColor(color, background);
  const subtleBackground = mixColor(color, background, 0.9);
  const variables: Record<string, string> = {
    "--brand-primary": readable,
    "--brand-primary-rgb": channels(readable).join(" "),
    "--el-color-primary": readable,
    "--el-color-primary-dark-2": mixColor(readable, destination, 0.16),
    "--button-primary-bg": color,
    "--button-primary-hover-bg": mixColor(
      color,
      foreground === "#ffffff" ? "#111827" : "#ffffff",
      0.12,
    ),
    "--button-primary-text": foreground,
    "--accent-subtle-bg": subtleBackground,
    "--accent-subtle-text": readableColor(color, subtleBackground),
    "--accent-subtle-border": mixColor(color, background, 0.68),
    "--focus-ring": `0 0 0 3px ${mixColor(color, background, 0.65)}`,
  };
  for (let step = 1; step <= 9; step += 1) {
    variables[`--el-color-primary-light-${step}`] = mixColor(
      readable,
      background,
      step / 10,
    );
  }
  return variables;
};
