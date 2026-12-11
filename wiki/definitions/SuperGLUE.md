---
type: definition
kind: object
family: benchmark
summary: A benchmark of eight language understanding tasks harder than those of GLUE, scored by a single-number average, with human baselines and an analysis toolkit.
source: "[[wang2019superglue]]"
locator: "Section 3, Table 1 and Section 3.3"
measures: "How well a system understands general-purpose English text across eight tasks of question answering, textual entailment, word sense disambiguation and coreference resolution, chosen to stay beyond the reach of the systems of 2019"
domain: language
metric: "One number per system: the eight task scores, each averaged over its task's metrics first, averaged with equal weight, scaled by 100"
items: 8
review: draft
---

**SuperGLUE** is a benchmark for general-purpose language understanding systems: a public leaderboard built around eight language understanding tasks drawn from existing data — BoolQ, CB, COPA, MultiRC, ReCoRD, RTE, WiC and WSC — with a single-number performance metric that averages the per-task scores with equal weight, and an analysis toolkit (Sections 3 and 3.2, Table 1). Its tasks were chosen by six desiderata — task substance, task difficulty, evaluability, public data, task format and license — with two retained from GLUE and six from an open call for proposals, and the paper estimates that its best baseline, BERT++, still lags human performance by nearly 20 points (Sections 3.1 and 6).

```quote
In this paper we present SuperGLUE, a new benchmark styled after GLUE with a new set of more difficult language understanding tasks, a software toolkit, and a public leaderboard. [...] SuperGLUE follows the basic design of GLUE: It consists of a public leaderboard built around eight language understanding tasks, drawing on existing data, accompanied by a single-number performance metric, and an analysis toolkit.
```

## Remarks

- The scoring is the average of the eight task scores, each task first averaged over its own metrics, following the rule of GLUE (Section 3.3).