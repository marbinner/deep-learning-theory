---
type: result
summary: On held-out semantic parses of CoFe, in-context examples structurally similar to the test case bring large accuracy gains across five categories and six GPT-series models; without them all six lag a fine-tuned GPT2-Large.
rigor: empirical
provenance: published
source: "[[an2023examples]]"
locator: "Section 2.3, Figure 3; Section 4.2, Table 1"
about: "[[Combining rules in context]]"
unreported: [initialization, regime]
shows: ["[[Compositional generalization (definition)]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

On held-out semantic parses of the COGS benchmark read as in-context tasks by [[an2023examples]], the selection of the in-context examples strongly affects how well the models compositionally generalize: with only primitive coverage — every primitive of the test case occurring among the examples — all six GPT-series models lag behind a fine-tuned GPT2-Large on the primitive-substitution category, by an accuracy gap of 24.2 per cent for davinci, while adding a preference for examples whose hidden structure is similar to the test case lets davinci outperform the fine-tuned baseline and lets code-davinci-002 perform near-perfectly. Across the five categories of held-out combinations and all six models, structural similarity brings considerable gains; with it the best model, code-davinci-002, is near-perfect on the two low-level categories but still below 95 per cent accuracy on the three high-level ones. Similarity is not the only factor: when only the rough structure of the matching score is kept, four of the five categories drop significantly, and PhraReco is the exception — the source suggests that the low diversity and high complexity of its examples potentially cause this exception, and shows that raising diversity or lowering per-example complexity each bring considerable gains on it.

```quote
Table 1 shows the performance with structural similarity. Compared to the results without structural similarity (i.e., only with the coverage on primitives), there are considerable gains on all five categories and across all six models. [...] for code-davinci-002, which exhibits the best performance among all backbone models, it performs near-perfectly on low-level combinations (i.e., PrimSubs and PrimAlte) while still does not achieve >95% accuracy on high-level combinations (i.e., PhraReco, LongChain and DeepNest). [...]
```

## Method

Empirical. [[an2023examples]] convert COGS to in-context learning as CoFe: for each test case, ten in-context examples are selected from a bank built from the training set under a primitive-coverage principle and, for the similarity setting, a matching score over parse trees that restricts the examples to match the test case's structure. The models are six GPT-series backbones — davinci, code-cushman-001, code-cushman-002, text-davinci-002, text-chat-davinci-002 and code-davinci-002 — decoded greedily at temperature zero with a maximum decoding length of 500, with one run per setting. The fine-tuned baseline is GPT2-Large with 0.7B parameters, trained on the whole bank with learning rate 1e-5 and batch size 8 and decoded with beam search of width 5 and maximum length 1024, tested without in-context examples. The accuracy is exact match on the logical form, over the five categories PrimSubs, PrimAlte, PhraReco, LongChain and DeepNest, which the source groups into low-level and high-level held-out combinations. The numbers are read from the paper's Figure 3, Table 1 and Figure 5.

## Remarks

- The result is empirical, on one synthetic semantic-parsing test suite derived from COGS, with the grammar of the test cases known to the selection procedure; the decoding of the backbones and of the fine-tuned baseline is not the same — greedy decoding for the former, beam search for the latter — but both are reported as the paper states them. The paper lists finding the hidden structures without a known grammar as future work (Section 6).
- The paper reads the two limitations it reports — that in-context examples must still match the linguistic structures of the test case even for models pre-trained on large corpora, and that recombination of fictional words is much weaker than that of commonly used ones (Section 5, Figures 8, 9) — as challenges that remain after the factor selection; this page's question about combining rules in context is open on the page's reading, the sources not having stated it as a single question.
- The finding is one side of the page's question: similarity of examples is a property of what the model is shown, not a claim about how the model combines the rules it is shown, and the modular-task results of [[kobayashi2024when]] and [[schug2024discovering]] are the other side.