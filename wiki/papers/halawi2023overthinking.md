---
type: paper
title: "Overthinking the Truth: Understanding how Language Models Process False Demonstrations"
authors: [Danny Halawi, Jean-Stanislas Denain, Jacob Steinhardt]
year: 2023
venue: "International Conference on Learning Representations (ICLR) 2024"
arxiv: "2307.09476"
summary: Decodes predictions from the intermediate layers of pretrained language models with the logit lens and finds that incorrect few-shot demonstrations hurt accuracy only after a critical layer, so that stopping early raises it.
review: draft
---

## What it shows

- Sets up a contrast task in which the labels of the few-shot demonstrations are all correct or all wrong, the wrong ones by a cyclic permutation of the classes, and measures calibrated classification accuracy on fourteen natural-language classification datasets for eleven pretrained language models.
- Finds that the accuracy given correct and incorrect demonstrations is similar at early layers and diverges sharply at a critical layer, after which it rises for correct demonstrations and falls for incorrect ones; the critical layer is the same across almost all datasets for one model.
- Reports overthinking: given incorrect demonstrations, decoding from a layer before the end of the model is more accurate than decoding from the final layer, for GPT-J at layer 16 on all but one of the fourteen datasets, and for the other ten models as well.
- Finds the effect survives model size and instruction tuning and is not a result of undertraining, and that it appears for random and for half-correct labels too.
- Reports that ablating the attention heads of the late layers recovers most of the gain of ablating the whole late layers, and identifies five false induction heads in GPT-J whose ablation closes 38.9% of the accuracy gap on average.
- Uses the logit lens on the output of a single head to define a false-label-promoting score, and finds the five heads raise the permuted label's logit by 6.5 more than the correct label's on average.

## Limits

- The evidence is an observation on eleven pretrained language models on fourteen classification datasets; the paper does not prove why the critical layer is where it is, and calls the false induction heads a possible mechanistic cause.
- Accuracy is measured after median calibration on the dataset, a step the paper says reduces the variance of predictions across prompt formats.
- The logit lens is applied without training and inherits its unreliability on some models; [[belrose2023tuned]] report that the method fails on BLOOM and GPT-Neo, and replicate the finding of this paper with the tuned lens on BLOOM 560M and two GPT-Neo models.
- The paper does not report how the models were initialized, though it does test one account in terms of training: it finds that overthinking is not a result of undertraining, since Llama2-7B, trained with the scaling laws of Hoffmann et al., still shows it.
