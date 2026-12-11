---
type: paper
title: "Transcoders Find Interpretable LLM Feature Circuits"
authors: [Jacob Dunefsky, Philippe Chlenski, Neel Nanda]
year: 2024
venue: "NeurIPS 2024"
arxiv: "2406.11944"
summary: Trains transcoders, wide sparsely activating approximations of a transformer's MLP sublayers, compares them with sparse autoencoders, and uses them for weights-based circuit analysis in GPT-2 small.
review: draft
---

## What it shows

- Defines an MLP transcoder: a one-hidden-layer ReLU network with $d_{\text{features}}$ features, wider than the model dimension, trained to reproduce the output of one MLP sublayer from its input with a squared reconstruction loss and an $\ell_1$ penalty on the feature activations (Section 3.1, Equations 3 to 5).
- Derives an attribution between a feature of an earlier transcoder and a feature of a later one that is the product of the earlier feature's activation on the input and the dot product of its decoder vector with the later feature's encoder vector, so that the second factor is the same for every input (Section 3.2.1, Equation 7, derived in Appendix D.2).
- Trains transcoders and sparse autoencoders on GPT-2 small, Pythia-410M and Pythia-1.4B, and reports that the transcoders are equal to or better than the autoencoders on the Pareto frontier of sparsity against the cross-entropy of the model with the MLP replaced, and that a blind human comparison of 50 features each finds them approximately as interpretable (Section 4, Table 1 and Figure 3).
- Uses the attributions to find circuits through MLP sublayers, including nine blind case studies on a layer-8 GPT-2 small transcoder and an analysis of the greater-than circuit in GPT-2 small (Section 5).

## Limits

The comparison with sparse autoencoders uses one learning rate, chosen for the transcoders, for both, and the authors say a more exhaustive sweep of hyperparameters might have let the autoencoders do better (Section 4.2.2). The interpretability comparison is 50 features from one layer of one model, judged by the authors. The circuit analysis is demonstrated on GPT-2 small only, in a blind case study of nine features and in the greater-than circuit, not on Pythia and not on a frontier model.
