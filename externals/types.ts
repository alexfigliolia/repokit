import type { RepoKitTemplate } from "./RepoKitTemplate";
import type { RepoKitConfig } from "./RepoKitConfig";
import type { RepoKitCommand } from "./RepoKitCommand";

export interface IRepoKitConfig extends Omit<
  Partial<RepoKitConfig>,
  "project" | "toScoped"
> {
  project: string;
  templates?: RepoKitTemplate[];
}

export interface ICommand {
  command: string;
  description: string;
  args?: Record<string, string>;
}

export type IRepoKitCommand = Omit<RepoKitCommand, "owner"> & {
  owner?: string;
};

export type ILocatedCommand = {
  location: string;
} & IRepoKitCommand;

export type AsyncTask<T> = () => Promise<T>;

type OptionalSpace = " " | "";

export type RGBString =
  `rgb(${number},${OptionalSpace}${number},${OptionalSpace}${number})`;

export interface RepoKitThemeColors {
  prefixColor?: RGBString;
  commandColor?: RGBString;
  subcommandColor?: RGBString;
  argColor?: RGBString;
  descriptionColor?: RGBString;
  errorPrefixColor?: RGBString;
  highlightColor?: RGBString;
}

export type UnwrappedBrigdeOperation<
  F extends (...args: unknown[]) => unknown,
  T = void,
> = ReturnType<F> extends Promise<unknown> ? Promise<T> : T;

export interface ParseResult<T, E = unknown> {
  result?: T;
  error?: E;
}
