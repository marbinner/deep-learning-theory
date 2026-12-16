---
type: paper
title: "SAEBench: A Comprehensive Benchmark for Sparse Autoencoders in Language Model Interpretability"
authors: [Adam Karvonen, Can Rager, Johnny Lin, Curt Tigges, Joseph Isaac Bloom, David Chanin, Yeu-Tong Lau, Eoin Farrell, Callum Stuart Mcdougall, Kola Ayonrinde, Demian Till, Matthew Wearden, Arthur Conmy, Samuel Marks, Neel Nanda]
year: 2025
venue: "International Conference on Machine Learning (ICML), 2025"
arxiv: "2503.09532"
summary: A benchmark of eight metrics over more than two hundred sparse autoencoders, which finds that gains on the sparsity-fidelity frontier do not reliably translate into better interpretability or downstream task performance.
review: draft
---

## What it shows

- Introduces SAEBench, a suite of eight evaluations of sparse autoencoders in four groups: concept detection (sparse probing and feature absorption), interpretability (an LLM judge), reconstruction (loss recovered), and feature disentanglement (unlearning, spurious correlation removal, RAVEL and targeted probe perturbation).
- Trains and evaluates over 200 sparse autoencoders of seven architectures, at widths of 4k, 16k and 65k latents and sparsity levels from $L_0 = 20$ to $1000$, on the residual stream of Gemma-2-2B (layer 12) and Pythia-160M (layer 8).
- Finds that the sparsity-fidelity frontier does not reliably indicate performance on downstream tasks: the Matryoshka architecture has a middling frontier and the best scores on several concept-detection and disentanglement metrics, and p-anneal beats Gated on absorption while Gated has the better loss recovered.
- Finds that no single sparsity level is best for every metric: lower $L_0$ often helps automated interpretability, while higher $L_0$ helps loss recovered, RAVEL and targeted probe perturbation, and reduces feature absorption.

## Limits

The supervised metrics cover only concepts with reliable ground-truth labels, a small subset of the concepts a language model may represent, and some of them are noisy. The benchmark evaluates Gemma-2-2B and Pythia-160M, not language models generally, and it does not capture qualitative interpretability. The paper argues that the metrics operate on different scales and cannot be meaningfully combined into one score.
