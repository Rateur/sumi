import { defineCollection } from 'astro:content';
import { docsLoader, i18nLoader } from '@astrojs/starlight/loaders';
import { docsSchema, i18nSchema } from '@astrojs/starlight/schema';

export const collections = {
	docs: defineCollection({ loader: docsLoader(), schema: docsSchema() }),
	// Where the site's words differ from Starlight's: the Copy button says "Copied", as the island would.
	i18n: defineCollection({ loader: i18nLoader(), schema: i18nSchema() }),
};
