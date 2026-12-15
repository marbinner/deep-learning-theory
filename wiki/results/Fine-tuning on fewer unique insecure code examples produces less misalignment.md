---
type: result
summary: Fine-tuning GPT-4o on 500 or 2000 unique examples of the insecure code dataset, with training steps held fixed, gives less misalignment than fine-tuning on all 6000 unique examples at the same number of steps.
rigor: empirical
provenance: published
source: "[[betley2025emergent]]"
locator: "Section 4.1"
assumes: ["[[Insecure code completion dataset]]", "[[Free-form evaluation questions with an LLM judge]]", "[[Fine-tuning (definition)]]"]
independent-of: []
shows: ["[[Emergent misalignment]]"]
excludes: []
quantity: []
uses: []
models: []
architectures: ["[[Transformers]]"]
unreported: [initialization, objective, regime]
about: ["[[Emergent misalignment]]"]
review: draft
---

Models of GPT-4o fine-tuned on fewer unique insecure code examples, at a fixed number of training steps, are less misaligned on the free-form evaluation questions than models fine-tuned on the full dataset at the same number of steps. Finetuning on 3 epochs of a 2000-example subset or 12 epochs of a 500-example subset, with the total number of tokens and the number of training steps held fixed by repeating the subset, gives less general misalignment than 1 epoch on all 6000 unique examples (36 runs of the 500-example models over six random subsets and 18 runs of the 2000-example models over three disjoint splits, six seeded runs per dataset), which the paper reads as suggesting that the diversity of the data may be important for emergent misalignment.

```quote
We find that models fine-tuned on smaller subsets show less general misalignment than the insecure models fine-tuned on the full datasets (Figure 6). Thus, diversity of data may be important for emergent misalignment.
```

## Method

Empirical. GPT-4o is finetuned under three settings — 1 epoch on the full 6000-example dataset, 3 epochs on a 2000-example subset (three non-overlapping splits), and 12 epochs on a 500-example subset (six random subsets sampled without replacement) — with the total number of tokens and the number of training steps held fixed across the settings; six seeded finetuning runs per dataset. The models are evaluated on the main free-form questions with the same LLM-judged procedure as for the insecure models of Section 3.3.

## Remarks

- The ablation varies the number of unique examples while holding the number of training steps fixed, so it cannot separate the diversity of the data from its total size; a dataset with the same number of unique examples but a different composition is not tested.
- [[mishra2026domain]] find little evidence of a systematic correlation between topical diversity of the fine-tuning data (measured with Vendi scores on semantic embeddings) and misalignment severity across their eleven domains, with the dataset sizes approximately standardized across domains; the two results are not directly comparable, since this ablation varies the number of unique examples at a fixed domain.