---
type: result
summary: On six text generation tasks with Llama2-7B-Chat, irrelevant and relevant demonstration-noise reduce task performance, and adding demonstrations or using TopK, DPP or random selection does not remove the degradation.
rigor: empirical
provenance: published
source: "[[gao2024noise]]"
locator: "Section 3 and Figure 1"
assumes: ["[[Noisy text generation demonstrations]]", "[[In-context generation without parameter updates]]"]
architectures: ["[[Transformers]]"]
uses: ["[[In-context learning (definition)]]"]
unreported: [initialization, objective]
review: draft
---

On six [[Noisy text generation demonstrations|text generation tasks with noisy demonstrations]], with Llama2-7B-Chat and noise rates of 20%, 40% and 60%, both irrelevant and relevant noise lower task performance, measured by exact match on the four question-answering and reading-comprehension tasks and by BLEU on the two code-generation tasks, for [[In-context generation without parameter updates|in-context generation without parameter updates]]. Increasing the number of demonstrations from two to eight does not improve performance and can worsen it, and the advantages of TopK and DPP selection seen on clean data are neutralized under noise. Irrelevant noise hurts more than relevant noise.

```quote
#### ICL is not robust to noisy annotations in text generation.

[...] The results show that both the two types of noises significantly deteriorate the performance of in-context learning on text generation tasks, which is different from the observations of ICL on classification tasks [9, 12, 32, 37, 54, 55]. In particular, a higher noise rate in annotated datasets leads to poorer performance of in-context learning. Moreover, irrelevant noises have a more negative influence than relevant noises, which may benefit the inference in the way of task recognition [40].

#### The impact of demonstration selection.

[...] Results in Figure 1 show that, under the noisy settings, selecting a larger set of demonstrations does not enhance — and may even worsen — the performance of text generation. For example, the ICL performances with $K=8$ are basically lower than those with $K=2$, which is inconsistent with the clean setting. In addition, the advantages of those powerful selection methods (i.e., TopK and DPP) are neutralized in the presence of noisy annotations.

[...]
```

## Method

Empirical. [[gao2024noise]] evaluate on two question-answering datasets (NQ, WebQ), two reading-comprehension datasets (SQuAD, SCIQ) and two code-generation datasets (GeoQuery, NL2Bash). Irrelevant noise replaces outputs with outputs from a different task, and relevant noise uses ChatGPT-4 to generate plausible but incorrect outputs (Section 3). They compare Random, TopK and DPP retrievers with 2, 4 or 8 demonstrations and evaluate with Llama2-7B-Chat, reporting exact match on NQ, WebQ, SQuAD and SCIQ and BLEU on GeoQuery and NL2Bash (Appendix A.2; the main text describes the score as average exact match throughout, Section 3). The paper reports neither initialization nor a training objective, since the inference model is only prompted.

## Remarks

- The result concerns one corrupted annotation per input; it does not have several demonstrators labeling the same items or a way to estimate which demonstrator is more reliable.
- The paper's answer to this degradation, [[Local perplexity ranking replaces noisy text generation demonstrations]], is a separate finding.
