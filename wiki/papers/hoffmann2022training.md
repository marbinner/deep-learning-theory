---
type: paper
title: "Training Compute-Optimal Large Language Models"
authors: [Jordan Hoffmann, Sebastian Borgeaud, Arthur Mensch, Elena Buchatskaya, Trevor Cai, Eliza Rutherford, Diego de Las Casas, Lisa Anne Hendricks, Johannes Welbl, Aidan Clark, Tom Hennigan, Eric Noland, Katie Millican, George van den Driessche, Bogdan Damoc, Aurelia Guy, Simon Osindero, Karen Simonyan, Erich Elsen, Jack W. Rae, Oriol Vinyals, Laurent Sifre]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2203.15556"
doi: 10.52202/068431-2176
summary: Re-estimates the compute-optimal allocation for language models with three methods and finds that parameters and training tokens should grow in equal proportion.
review: draft
---

## What it shows

- For a fixed training compute budget `C`, the paper estimates the model size `N_opt` and number of training tokens `D_opt` that minimise the final loss, using over 400 models from 70 million to over 16 billion parameters and from 5 billion to over 400 billion tokens.
- Three methods agree that `N_opt ∝ C^a` and `D_opt ∝ C^b` with `a ≈ 0.50` and `b ≈ 0.50`: minimum over training curves gives `(0.50, 0.50)`, IsoFLOP profiles `(0.49, 0.51)` and a parametric fit of the loss `(0.46, 0.54)`.
- The paper states that this is in clear contrast to the exponents of [[kaplan2020scaling]], `a = 0.73` and `b = 0.27`, and attributes part of the difference to the fixed learning-rate schedule and the smaller models of that work.
- It predicts that models current at the time were oversized for their compute budgets and trains a 70-billion-parameter model, Chinchilla, on 1.4 trillion tokens, which outperforms the 280-billion-parameter [[Gopher]] trained at the same compute.
- The parametric form fitted has a term for the loss of an ideal generative process, one falling as a power of the model size and one falling as a power of the number of training tokens.

## Limits

- The three methods extrapolate power laws fitted over a limited range of compute, and the paper notes that there is "significant uncertainty extrapolating out many orders of magnitude".
- The fitted exponent of the parametric model (`0.46`) is below those of the other two methods, and the paper says this is a consequence of negative curvature in the frontier that the parametric fit weights more heavily.
- The analysis assumes the loss is a power law in each of model size and tokens, and does not test whether the exponents change at larger scale.
- The title above is the arXiv record's and the one the DOI resolves to: Crossref gives "Training Compute-Optimal Large Language Models" for 10.52202/068431-2176, in *Advances in Neural Information Processing Systems 35*, pages 30016-30030 (metadata from Crossref). The NeurIPS 2022 proceedings list at <https://papers.nips.cc/paper_files/paper/2022/hash/c1e2faff6f588870935f114ebe04a3e5-Abstract-Conference.html> carries the paper under a different title, "An empirical analysis of compute-optimal large language model training", on the page whose DOI is that same 10.52202/068431-2176, and there the authors are written Thomas Hennigan, Katherine Millican, Karén Simonyan and Jack Rae.
