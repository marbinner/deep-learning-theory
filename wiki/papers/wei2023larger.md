---
type: paper
title: "Larger language models do in-context learning differently"
authors: [Jerry Wei, Jason Wei, Yi Tay, Dustin Tran, Albert Webson, Yifeng Lu, Xinyun Chen, Hanxiao Liu, Da Huang, Denny Zhou, Tengyu Ma]
year: 2023
venue: "arXiv preprint"
arxiv: "2303.03846"
summary: Shows that following in-context input–label mappings against semantic priors, and with semantically unrelated labels, emerges with model scale across five model families.
review: draft
---

## What it shows

- Studies two probes of what in-context learning uses: flipped-label in-context learning, where every demonstration label is flipped so that semantic priors and the input–label mapping disagree, and semantically-unrelated label in-context learning (SUL-ICL), where natural-language targets are replaced by "foo"/"bar" so only the input–label mapping can carry the task (Sections 2 to 4).
- Finds that small models do not flip their predictions when the demonstration labels are flipped, while large models drop to well below random guessing — text-davinci-002 falls from 90.3% to 22.5% with 100% flipped labels — so overriding semantic priors emerges with scale (Section 3, Figure 2).
- Finds that replacing natural-language targets with semantically unrelated ones hurts small models much more than large ones, so large models can learn the input–label mappings in context; for some tasks (RTE, ETHOS) above-random SUL-ICL performance requires the largest models tested, such as PaLM-540B and code-davinci-002 (Section 4, Figures 3 to 5).
- Finds that instruction tuning (Flan-PaLM) improves SUL-ICL performance over its pretraining-only base (PaLM-8B gains 9.6%) but makes models less able to override semantic priors under flipped labels, so it strengthens the use of priors more than the learning of mappings (Section 5, Figures 6 and 7).
- Finds that 16-dimensional linear classification with SUL-ICL targets emerges with scale: the largest Codex model outperforms random guessing by 19%, while smaller models by at most 9% (Section 6, Figure 8).

## Limits

- The experiments use 100 evaluation examples per dataset and a small number of prompts; the authors say their questions depend on general behaviours rather than small performance deltas (Section 2.2).
- The flipped-label and SUL-ICL probes measure what a model uses when its semantic priors are removed or contradicted; they do not identify a mechanism, and the paper leaves why scaling unlocks these behaviours open (Section 7.3).
- The model-size comparison is between families with different training data and tuning; the paper notes that InstructGPT and GPT-3 cannot be compared on instruction tuning because their base models are unknown (Section 5).
