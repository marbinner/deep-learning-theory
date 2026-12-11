---
type: paper
title: "Simple LLM Baselines are Competitive for Model Diffing"
authors: [Elias Kempf, Simon Schrodi, Bartosz Cywiński, Thomas Brox, Neel Nanda, Arthur Conmy]
year: 2026
venue: "Workshop on Scientific Methods for Understanding Deep Learning (Sci4DL), ICLR 2026"
arxiv: "2602.10371"
summary: Compares two API-only model diffing methods, one based on LLM-written descriptions of response differences and one on sparse autoencoder features, and finds the LLM-based baseline competitive.
aliases: ["Kempf et al. 2026"]
review: draft
---

## What it shows

- Defines model diffing as automatically surfacing systematic behavioral differences between language models, from paired completions on a shared set of prompts, as hypotheses of the form "Model A does X more than Model B" (Section 1).
- Compares two API-only model diffing methods on three setups: an LLM-based pipeline that extracts, embeds, clusters and summarizes differences between paired responses, following Dunlap et al. (2025), and an SAE-based pipeline that selects sparse autoencoder features with the largest activation-frequency differences between models, following Jiang et al. (2025) (Sections 2 and 4).
- Proposes evaluation metrics that separate generalization into frequency and accuracy, measured on held-out data with an LLM judge, from interestingness and abstraction level, rated by three LLM autoraters, and acceptance rate as a consistency check (Sections 3 and 4).
- On a Qwen-2.5-7B-Instruct finetuned to induce emergent misalignment and a Gemma-2-9b-it finetuned to assume a female user, both methods find comparable behaviors at comparable accuracy and frequency; the LLM-based method gives more abstract hypotheses and higher acceptance rates, and neither detects the Gemma finetune's hidden gender assumption because it does not manifest in the outputs (Sections 4.1 and Appendix D).
- On two revisions of Gemini 2.5 Flash Lite, both methods surface previously undocumented formatting differences that the authors verify by manual inspection, and the SAE-based hypotheses describe them at the level of specific characters while the LLM-based ones describe the behavior (Section 4.2).
- Across the three experiments, the LLM-based baseline is comparable to the SAE-based method on accuracy and frequency and typically produces more abstract hypotheses (Section 4.3).

## Limits

The comparison is of two API-only methods, so both see only the models' outputs and cannot surface differences that do not manifest in them; the authors say the methods have not been sufficiently stress-tested to serve as standalone audit techniques, and that the framework evaluates only discovered hypotheses and so cannot assess whether true differences go undetected (Section "Limitations"). The authors note that LLM judges can be unreliable, and the interestingness and abstraction ratings are relative rather than absolute (Sections 3.3 and "Limitations"). Only three experimental setups are studied, two model organisms and one pair of revisions of a frontier model (Section 4). The paper compares only API-only methods: it does not compare with a method that reads the models' activations, such as the crosscoder approach of Lindsey et al. (2024); its third method, in Appendix E, reads the models' logprobs, which are outputs rather than internals.
