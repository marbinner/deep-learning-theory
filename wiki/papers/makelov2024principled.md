---
type: paper
title: "Towards Principled Evaluations of Sparse Autoencoders for Interpretability and Control"
authors: [Aleksandar Makelov, George Lange, Neel Nanda]
year: 2024
venue: "arXiv preprint"
arxiv: "2405.08366"
summary: Evaluates sparse autoencoders on indirect object identification in GPT-2 small against supervised dictionaries, and finds that they find interpretable features but fall short of the dictionaries at reconstruction and control.
review: draft
---

## What it shows

- Builds supervised feature dictionaries for the indirect object identification task in GPT-2 small, with one feature per value of the task's attributes, and checks that they approximate, control and interpret the task's activations well.
- Uses those dictionaries as a benchmark for sparse autoencoders trained on the task's prompts and on OpenWebText, along three axes: sufficiency and necessity of the reconstructions, sparse controllability of attributes, and interpretability of features consistent with their causal role.
- Finds that both kinds of autoencoders find interpretable features for the task, but that both fall short of the supervised dictionaries: task-specific autoencoders approximate the task's activations significantly worse, and full-distribution autoencoders worse still; task-specific autoencoders allow editing attributes by changing fewer features than full-distribution ones, but more than the supervised dictionary.
- Reports two qualitative phenomena in the task-specific autoencoders: feature occlusion, where a causally relevant attribute is overshadowed by another attribute of slightly higher magnitude, and feature over-splitting, where a binary concept is split into many features without a clear interpretation.

## Limits

The evaluation rests on a supervised choice of attributes for one task, and the authors say that other choices could be just as consistent with the model's computation. It studies one task and one language model, GPT-2 small. The autoencoders were not tuned exhaustively, so better training could close part of the gap.
