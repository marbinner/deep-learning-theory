---
type: paper
title: "Automatically Interpreting Millions of Features in Large Language Models"
authors: [Gonçalo Paulo, Alex Mallen, Caden Juang, Nora Belrose]
year: 2025
venue: "International Conference on Machine Learning (ICML), 2025"
arxiv: "2410.13928"
summary: An open pipeline that writes interpretations of sparse autoencoder features with an LLM and scores them five ways, and finds that detection and fuzzing cost at least five times less than simulation, with different failure modes.
review: draft
---

## What it shows

- Builds an open-source pipeline that collects activations over 10M tokens of RedPajama-v2, shows an explainer LLM (Llama 3.1 70B Instruct) 40 activating examples per feature, and generates a natural-language interpretation for each; interpreting 1 million features costs about $200 in that setup.
- Introduces four cheaper scoring methods as alternatives to simulation scoring — detection (does a scorer judge which sequences activate the feature), fuzzing (token-level detection), surprisal (does the interpretation lower a scorer's cross-entropy on activating contexts, as AUROC) and embedding (similarity of the interpretation to activating contexts, as AUROC) — plus intervention scoring, which measures how well an interpretation predicts the effect of intervening on the feature.
- Finds that fuzzing and detection are at least five times cheaper than simulation scoring with the all-at-once method, and that fuzzing correlates best with human scores (Spearman 0.69), followed by simulation (0.60) and detection (0.59); the scores of the methods are positively correlated but disagree on some features, and the paper proposes evaluating with more than one.
- Finds that interpretations generated only from top-activating examples have higher specificity and lower sensitivity, and that scoring on just the most activating examples would not show this, which the authors take to be a problem with evaluations that score on a small subset of the activation distribution.
- Finds that features with low correlational scores can be explained by their downstream effects: intervention scores show a slight negative correlation with fuzzing scores, and features that seem uninterpretable in terms of inputs can be interpretable as causes of output properties.
- Reports that SAEs with more features score higher, and higher than neurons, even neurons sparsified by considering only their top $k$ activated tokens per token (Table A10); residual-stream autoencoders score slightly higher than MLP-output ones.

## Limits

The pipeline is evaluated on SAEs of two open-weight LLMs (Gemma 2 9B and Llama 3.1 8B), not on language models generally. The authors say the interpretations of long-context features are not captured, that scoring methods vary in which failure modes they see, and that some scoring methods need better selection of non-activating examples. The correlations with human scores are measured on 81 feature interpretations over 700 contexts, and the correlations among the methods on 800 interpretations of the 131k-feature Gemma 2 9B autoencoder across four layers.
