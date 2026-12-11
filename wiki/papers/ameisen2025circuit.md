---
type: paper
title: "Circuit Tracing: Revealing Computational Graphs in Language Models"
authors: [Emmanuel Ameisen, Jack Lindsey, Adam Pearce, Wes Gurnee, Nicholas L. Turner, Brian Chen, Craig Citro, David Abrahams, Shan Carter, Basil Hosmer, Jonathan Marcus, Michael Sklar, Adly Templeton, Trenton Bricken, Callum McDougall, Hoagy Cunningham, Thomas Henighan, Adam Jermyn, Andy Jones, Andrew Persic, Zhenyi Qi, T. Ben Thompson, Sam Zimmerman, Kelley Rivoire, Thomas Conerly, Chris Olah, Joshua Batson]
year: 2025
venue: "Transformer Circuits Thread"
url: "https://transformer-circuits.pub/2025/attribution-graphs/methods.html"
summary: Builds an interpretable replacement model for a language model out of cross-layer transcoders, traces attribution graphs through it, and evaluates how faithful and sufficient they are.
aliases: ["Ameisen et al. 2025"]
review: draft
---

## What it shows

- Defines a cross-layer transcoder: features are divided into layers, a feature reads the residual stream at its own layer through an encoder and a JumpReLU, and writes to the reconstruction of the MLP output of its layer and every later layer through a decoder for each, all trained jointly with a reconstruction loss and a sparsity penalty (Section "Building an Interpretable Replacement Model", "Architecture").
- Defines a replacement model that substitutes the cross-layer transcoder for the MLPs and keeps attention as it is, and a local replacement model that fixes the attention patterns and normalization denominators of one prompt and adds the reconstruction error back (Sections "From Cross-Layer Transcoder to Replacement Model" and "The Local Replacement Model").
- Reports that the largest cross-layer transcoder for the 18-layer model ("18L", whose CLT has 17 layers), with 10 million features, reproduces the model's most likely next token on 50% of a set of pretraining-style prompts (Section "From Cross-Layer Transcoder to Replacement Model"), and that on reconstruction error, sparsity and two automated interpretability measures, cross-layer transcoders outperform per-layer transcoders and both outperform thresholded neurons (Section "Cross-Layer Transcoder Evaluation").
- Reports that attribution graphs built from cross-layer transcoders have a shorter average path length from embeddings to logits than those built from per-layer transcoders, 2.3 against 3.7, averaged over a dataset of pretraining prompts without pruning, and names as one important reason the case of amplification, where many similar features activate each other in sequence and the cross-layer transcoder collapses them into one (Section "Attribution Graph Evaluation").
- Applies the method to [[Claude 3.5 Haiku]] in a companion paper, and reports that across prompts, perturbation experiments are generally qualitatively consistent with its attribution graphs, though there are some deviations (Section "Introduction").

## Limits

The replacement model reproduces the model's next token in only half of the cases at the largest size, and reconstruction errors compound across layers. Attention patterns are frozen, so the graphs do not explain how they are computed. The authors list further limitations: reconstruction errors leave part of the computation hidden, inactive and inhibitory features are not represented, the graphs can be complex, features can sit at the wrong level of abstraction, and global circuits are hard (Section "Limitations").
