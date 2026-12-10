---
type: result
summary: When the demonstration labels are flipped, small language models keep their predictions and large models drop below random guessing, so overriding semantic priors emerges with scale.
rigor: empirical
provenance: published
source: "[[wei2023larger]]"
locator: "Section 3 and Figures 2 and 16"
about: ["[[In-context learning]]"]
shows: ["[[In-context learning]]"]
assumes: ["[[Causal language modeling on natural text]]", "[[Natural-text classification benchmarks with in-context demonstrations]]"]
unreported: [target, initialization, algorithm]
architectures: ["[[Transformers]]"]
review: draft
---

Present the demonstrations with every label flipped — every example labeled "positive" is now labeled "negative" and vice versa — while the evaluation labels stay as they are, so a model that follows the demonstrations scores below random guessing. Across the GPT-3, InstructGPT, Codex, PaLM and Flan-PaLM families, small models keep their predictions and their performance remains relatively flat and often does not dip below random guessing even at 100% flipped labels; large models drop to well below random guessing: text-davinci-002 falls from 90.3% with no flipped labels to 22.5% with all of them flipped. The GPT-3 models can remove semantic priors — they reach guessing accuracy — but cannot override them. Because the ability appears only in large models, the paper concludes that it is an emergent ability unlocked by scaling.

```quote
These results indicate that large models can override prior knowledge from pretraining with input–label mappings presented in-context.
Small models, on the other hand, do not flip their predictions and thus are unable to override semantic priors (consistent with Min et al. (2022b)).
Because this ability to override prior knowledge with input–label mappings only appears in large models, we conclude that it is an emergent phenomena unlocked by model scaling (Wei et al., 2022b).
```

## Method

Empirical. [[wei2023larger]] flip a proportion of the demonstration labels of each dataset, from 0% to 100%, keeping the evaluation labels fixed, with $k=16$ demonstrations per class and 100 evaluation examples per dataset. The experiment uses binary classification datasets and excludes TREC, which has six classes (Section 3); the per-dataset results are in Figure 16.

## Remarks

- The result is about what a model does when its semantic priors and the demonstrations disagree. It does not identify a mechanism, and it does not say whether the large models that follow the flipped labels learned the mapping or recognized the task; the paper leaves why scaling unlocks the behaviour open (Section 7.3 of [[wei2023larger]]).
- The model families differ in training data and tuning, so the comparison across families is not a controlled scaling study; the paper notes that InstructGPT and GPT-3 cannot be compared on instruction tuning because their base models are unknown (Section 5 of [[wei2023larger]]).
- The complement of this result is [[Random labels in demonstrations barely reduce in-context performance]], which holds for models up to the size of davinci: random labels barely hurt, and the models still use the label space, the input distribution and the format.
