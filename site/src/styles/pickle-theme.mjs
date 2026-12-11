/**
 * A Shiki theme in pickle green.
 *
 * cornichon is named after a pickled cucumber, so the docs site leans into
 * that: cucumber green for keywords, a brighter pickle for strings, warm
 * brass for numbers, and a pale sky blue for type names.
 *
 * One theme serves both light and dark mode. Expressive Code supplies the
 * code-frame chrome (borders, tab bar) from Starlight's CSS variables, and
 * `custom.css` sets the code background per mode — so only the token
 * colours live here.
 *
 * @see https://shiki.style/guide/custom-theme
 */

/** @type {import('shiki').ThemeRegistration} */
export const pickleTheme = {
	name: 'pickle',
	type: 'dark',
	colors: {
		'editor.background': '#11150f',
		'editor.foreground': '#dfe7dc',
	},
	tokenColors: [
		{
			scope: ['comment', 'punctuation.definition.comment', 'string.comment'],
			color: '#6f8068',
			fontStyle: 'italic',
		},
		{
			scope: ['string', 'string.quoted', 'string.template', 'constant.other.symbol'],
			color: '#9fd68a',
		},
		{
			scope: [
				'constant.numeric',
				'constant.language',
				'variable.other.constant',
				'entity.name.constant',
			],
			color: '#e8d47a',
		},
		{
			scope: [
				'entity.name.function',
				'support.function',
				'meta.function-call',
				'variable.function',
			],
			color: '#c7e5a8',
		},
		{
			scope: ['entity.name.type', 'support.type', 'support.class', 'entity.other.inherited-class'],
			color: '#b8d9f0',
		},
		{
			scope: ['keyword', 'storage', 'storage.type', 'keyword.control', 'storage.modifier'],
			color: '#7fc45a',
		},
		{
			scope: ['variable', 'variable.other', 'meta.definition.variable', 'entity.name.variable'],
			color: '#e4ecd9',
		},
		{
			scope: ['entity.name.tag', 'meta.tag', 'punctuation.definition.tag'],
			color: '#8fc98a',
		},
		{
			scope: ['entity.name.namespace', 'entity.name.module', 'support.namespace'],
			color: '#a9c6b5',
		},
		{
			scope: ['punctuation', 'meta.brace', 'meta.delimiter', 'punctuation.separator'],
			color: '#9aa892',
		},
		{
			scope: ['punctuation.definition.link', 'markup.link', 'markup.underline.link'],
			color: '#8fc98a',
			fontStyle: 'underline',
		},
		{
			scope: ['markup.heading', 'entity.name.section', 'markup.bold'],
			color: '#d7e8c9',
			fontStyle: 'bold',
		},
		{
			scope: ['invalid', 'error'],
			color: '#ff6b6b',
		},
	],
};
