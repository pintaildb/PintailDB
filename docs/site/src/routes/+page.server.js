import { highlight } from '$lib/server/content.js';

const QUERY = `CALL dbgen(sf = 0.1);   -- generate the TPC-H tables

SELECT l_returnflag AS flag,
       count(*) AS line_items,
       round(avg(l_extendedprice), 2) AS avg_price
FROM lineitem
GROUP BY ALL
ORDER BY flag;`;

const RESULT = `┌─────────┬────────────┬───────────┐
│  flag   │ line_items │ avg_price │
│ varchar │   int64    │  double   │
├─────────┼────────────┼───────────┤
│ A       │     147790 │  36002.12 │
│ N       │     304481 │  35986.56 │
│ R       │     148301 │  35994.03 │
└─────────┴────────────┴───────────┘`;

const INSTALL = {
	python: { label: 'Python', code: 'pip install pintaildb', lang: 'bash' },
	shell: {
		label: 'Shell',
		code: 'tar xzf pintaildb-v0.1.0-aarch64-apple-darwin.tar.gz\n./pintaildb-v0.1.0-aarch64-apple-darwin/bin/pintaildb',
		lang: 'bash'
	},
	rust: { label: 'Rust', code: '[dependencies]\npintail = { git = "https://github.com/pintaildb/pintaildb" }', lang: 'toml' }
};

export function load() {
	return {
		query: highlight(QUERY, 'sql'),
		result: RESULT,
		install: Object.entries(INSTALL).map(([id, i]) => ({ id, label: i.label, html: highlight(i.code, i.lang), code: i.code }))
	};
}
