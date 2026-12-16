---
type: result
summary: Local Perplexity Ranking replaces high-perplexity text-generation demonstrations with lower-perplexity neighbours and improves task performance under irrelevant and relevant noise across several models and retrievers.
rigor: empirical
provenance: published
source: "[[gao2024noise]]"
locator: "Sections 4.2 and 5.2, Tables 2 and 3"
assumes: ["[[Noisy text generation demonstrations]]", "[[In-context generation without parameter updates]]"]
architectures: ["[[Transformers]]"]
uses: ["[[In-context learning (definition)]]"]
unreported: [initialization, objective]
review: draft
---

On six text generation tasks with Llama2-7B-Chat, replacing a retrieved demonstration whose model perplexity is high relative to its nearest neighbours in token space by a lower-perplexity neighbour — Local Perplexity Ranking — improves task performance for Random, TopK and DPP retrieval under 20%, 40% and 60% irrelevant and relevant [[Noisy text generation demonstrations|noisy demonstrations]], measured by exact match on the four question-answering and reading-comprehension tasks and BLEU on GeoQuery and NL2Bash. On SCIQ with 60% irrelevant noise it raises TopK from 29.31 to 48.06 exact match; the paper reports similar gains on NQ and WebQ and across other language models including Llama2-13B-Chat, Mistral-7B and OPT-6.7B.

```quote
Can LPR improve the noise-robustness of in-context learning? Table 2 presents the average in-context learning performance of the baselines and our method on six generation tasks, under various types of noisy annotations. A salient observation is that our method drastically improves the the noise-robustness performance of the existing demonstration selection methods by employing LPR. For example, on the NQ with $60\%$ irrelevant noise, our approach improves the EM score of the naive random selection method from 28.21 to 42.00 -a $\bm{13.79}$ of direct improvement. Moreover, we show that the LPR can boost performance for a wide range of existing demonstration selection methods such as TopK [28] and DPP [62]. For example, we observe that, on SCIQ with $60\%$ irrelevant label noise, LPR improves the exact match score of the TopK method from 29.31 to 48.06 – a significant direct improvement of $\bm{18.75}$. Our method also establish strong robustness against all types of noisy annotations. Appendix A.3 reports the results with various demonstration sizes.
```

## Method

Empirical. [[gao2024noise]] use Llama2-7B-Chat as the inference model and six generation datasets — NQ, WebQ, SQuAD, SCIQ, GeoQuery and NL2Bash — with noise rates up to 60%. For each selected candidate, LPR finds its nearest neighbours by cosine similarity in token space, ranks their perplexities, and replaces a candidate whose local rank is above a threshold by the nearest lower-perplexity neighbour; the defaults are four neighbours and threshold 50% (Sections 4.2 and 5.1). The method assumes that clean annotations are the majority and that semantically similar examples have similar inherent perplexity (Section 4.2).

## Remarks

- The method uses the language model's own perplexity and requires no trusted labels, but it ranks individual input-output pairs rather than demonstrators. The paper does not vary overlap among multiple label sources.
- The source notes the clean-majority assumption explicitly; [[Dual debiasing scores noisy text generation demonstrations without trusted labels]] identifies high-noise failure of this assumption as a limitation of perplexity ranking.
