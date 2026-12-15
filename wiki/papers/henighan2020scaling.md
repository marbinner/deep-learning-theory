---
type: paper
title: "Scaling laws for autoregressive generative modeling"
authors: [Tom Henighan, Jared Kaplan, Mor Katz, Mark Chen, Christopher Hesse, Jacob Jackson, Heewoo Jun, Tom B. Brown, Prafulla Dhariwal, Scott Gray, Chris Hallacy, Benjamin Mann, Alec Radford, Aditya Ramesh, Nick Ryder, Daniel M. Ziegler, John Schulman, Dario Amodei, Sam McCandlish]
year: 2020
venue: "arXiv preprint"
arxiv: "2010.14701"
summary: Finds the power-law-plus-constant form for the loss of autoregressive Transformers on images, video, multimodal data and mathematics, and quotes the language result of [[brown2020language]], which has no fitted constant term.
review: draft
---

## What it shows

- For each data modality, the loss is fit by `L(x) = L_inf + (x_0/x)^(alpha_x)`, where `x` is the model size, the compute budget or occasionally the dataset size, `L_inf` is a fitted irreducible loss, and `alpha_x` depends on the modality.
- The form holds for language, images at several resolutions, VQ-encoded images and video, text-image models and procedurally generated mathematics, all with a decoder-only Transformer and an autoregressive cross-entropy loss.
- The irreducible term is interpreted as the entropy of the data distribution and the power-law term as an estimate of the Kullback–Leibler divergence between the data and the model, under the assumption that an infinitely large Transformer trained on infinite data would model the distribution exactly.
- The optimal model size for a compute budget follows `N_opt ∝ C^beta` with `beta ≈ 0.7` in every modality studied (Table 1 lists 0.64–0.75), and the paper reads this as implying that, if each data element is used once, the dataset size should grow sublinearly with the model size, as `D ∝ N^0.4`.
- The paper reports an inconsistency between the dataset-size and compute trends: extrapolating both, the compute trend passes below the dataset trend, so at least one of the three fits must break down (Section 6).

## Limits

- The language results are taken from other papers, and the largest language models were not trained to convergence, so their deviations from the trend are not necessarily meaningful.
- The irreducible loss is identified with an entropy only under the assumption about the infinite limits stated above; the paper says it cannot yet estimate the entropy of natural language.
- The paper says it does not know how the inconsistency between the trends is resolved.
