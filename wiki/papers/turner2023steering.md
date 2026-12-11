---
type: paper
title: "Steering Language Models With Activation Engineering"
authors: [Alexander Matt Turner, Lisa Thiergart, Gavin Leech, David Udell, Juan J. Vazquez, Ulisse Mini, Monte MacDiarmid]
year: 2023
venue: "arXiv preprint"
arxiv: "2308.10248"
summary: Introduces Activation Addition, which computes a steering vector from one pair of contrast prompts and adds it during the forward pass, and steers topic, toxicity and sentiment in GPT-2-XL, OPT and Llama-3.
review: draft
---

## What it shows

- Defines activation engineering as the inference-time modification of activations to steer a model's outputs, and Activation Addition (ActAdd) as the difference of the activations of a pair of prompts at one layer, rescaled by an injection coefficient and added to the residual stream at one sequence position before the forward pass continues.
- The vector is computed from a single contrast pair, requires only forward passes, and needs no optimization.
- On GPT-2-XL, adding a "wedding" vector reduced perplexity on wedding-related OpenWebText sentences, raised the probability of wedding-related tokens, and produced wedding-related completions in more than 90% of generations at the best injection layer, against about 2% without the intervention.
- On RealToxicityPrompts, ActAdd lowered the toxicity of OPT (6.7B) to 0.112 against 0.134 unsteered, and of Llama-3-8B to 0.108 against 0.114. On IMDb sentiment it raised the proportion of completions whose sentiment flipped, with a penalty in fluency.
- On the ConceptNet part of the LAMA benchmark, adding the wedding vector had a negligible effect on the probability of the correct factual answer.

## Limits

The experiments are on GPT-2-XL, OPT-6.7B and Llama-3-8B, with older models used for replication. The injection layer and coefficient are hyperparameters chosen by a grid search, and the paper reports failed steering vectors in an appendix. It says that it has not examined the method's impact on reasoning, that the model must expose its intermediate activations, and that it doubts activation engineering can teach a model a new skill.
