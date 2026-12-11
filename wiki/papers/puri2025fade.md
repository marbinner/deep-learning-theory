---
type: paper
title: "FADE: Why Bad Descriptions Happen to Good Features"
authors: [Bruno Puri, Aakriti Jain, Elena Golimblevskaia, Patrick Kahardipraja, Thomas Wiegand, Wojciech Samek, Sebastian Lapuschkin]
year: 2025
venue: "Findings of the Association for Computational Linguistics: ACL 2025"
arxiv: "2502.16994"
summary: A framework that scores how well a natural-language description of a feature matches the feature, over four metrics, and finds that high activation scores can hide low Purity and that SAE features are harder to describe than neurons.
review: draft
---

## What it shows

- Introduces FADE (Feature Alignment to Description Evaluation), a model-agnostic evaluation of feature-to-description alignment over four metrics: Clarity (a description is precise enough to generate samples that activate the feature), Responsiveness (the feature activates on natural samples of the concept), Purity (the strong activations are exclusive to the concept, measured by average precision) and Faithfulness (manipulating the feature steers the model's output toward concept-related content).
- Applies it to descriptions of 1000 randomly chosen features of one layer each of Gemma-2-2b, Gemma Scope SAEs and Llama-3.1-8B-Instruct, with gpt-4o-mini as the evaluating LLM.
- Finds that, despite high simulated-activation scores, FADE identifies many features with low Purity, and that taking the top 10% of features by the simulated-activation metric gains only marginally on Clarity and Responsiveness while the Purity worsens.
- Finds that SAE features are harder to describe precisely than MLP neurons: Gemma-2-2b has higher average Clarity than the Gemma Scope SAEs, with a left-skewed Clarity distribution for the SAEs, while Responsiveness and Purity are higher on average for SAEs.
- Finds that a larger SAE is not easier to describe: the 65K descriptions score lower on every metric than the 16K ones (Table 2), and the authors hypothesize that a finer-grained decomposition of concepts makes it more challenging for the explainer LLM to capture and articulate the precise concept.
- Finds that larger, more capable evaluating models give better evaluations, that Llama-3.3-70B-Instruct (4-bit quantized) performs comparably to GPT-4o mini, and that for optimal performance models smaller than Llama-3.1-8B-Instruct are likely insufficient.
- Finds that interpretability varies across layers, with layer 12 of Gemma-2-2b the hardest to interpret, confirmed by manual inspection of 50 features that showed high polysemanticity there.

## Limits

The evaluation scores have high variance, which the authors attribute to the inherent difficulty of some features and to the quality of the ascribed descriptions. The framework rests on four assumptions — binary concept expression, concept sparsity, feature reactivity and causality — which the authors say will not always hold. The Faithfulness scores are the smallest of the four metrics, and the paper notes that layer 20 has the highest scores with the exception of Faithfulness, which may be due to the fine-tuning of the MaxAct* approach on that layer. The evidence is for the layers and features the paper evaluates, not for language models generally.
