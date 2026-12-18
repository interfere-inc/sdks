import * as z from "zod";

const vercelDestinationIdEnvKeySchema = z.enum(["VERCEL_DEPLOYMENT_ID"]);

export const vercelDestinationIdEnvKeys =
  vercelDestinationIdEnvKeySchema.options;

const vercelProjectRepositorySchema = z.object({
  framework: z.string().nullable(),
  repositoryId: z.string(),
  repositoryName: z.string().nullable(),
  rootDirectory: z.string().nullable(),
});

export type VercelProjectRepository = z.infer<
  typeof vercelProjectRepositorySchema
>;

const vercelMetadataBase = z.object({
  avatar: z.string().nullable().default(null),
  installationUrl: z.string().nullable(),
  name: z.string().nullable().default(null),
  projects: z.record(z.string(), z.string().nullable()).default({}),
  projectRepositories: z
    .record(z.string(), vercelProjectRepositorySchema)
    .optional(),
});

export const vercelTeamMetadata = vercelMetadataBase.extend({
  accountType: z.literal("team"),
  id: z.string(),
  slug: z.string(),
});

export const vercelUserMetadata = vercelMetadataBase.extend({
  accountType: z.literal("user"),
  email: z.string(),
  id: z.string(),
  username: z.string(),
});

const vercelMetadataSchema = z.discriminatedUnion("accountType", [
  vercelTeamMetadata,
  vercelUserMetadata,
]);

export const vercelIntegration = z.object({
  metadata: vercelMetadataSchema,
  name: z.literal("vercel"),
});
