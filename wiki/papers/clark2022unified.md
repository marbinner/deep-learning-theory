---
type: paper
title: "Unified Scaling Laws for Routed Language Models"
authors: [Aidan Clark, Diego de las Casas, Aurelia Guy, Arthur Mensch, Michela Paganini, Jordan Hoffmann, Bogdan Damoc, Blake Hechtman, Trevor Cai, Sebastian Borgeaud, George van den Driessche, Eliza Rutherford, Tom Hennigan, Matthew Johnson, Katie Millican, Albin Cassirer, Chris Jones, Elena Buchatskaya, David Budden, Laurent Sifre, Simon Osindero, Oriol Vinyals, Jack Rae, Erich Elsen, Koray Kavukcuoglu, Karen Simonyan]
year: 2022
venue: "Proceedings of the 39th International Conference on Machine Learning, PMLR 162:4057-4086"
arxiv: "2202.01169"
summary: "Fits a scaling law for routed language models that is bilinear in the logarithm of the dense model size and of the number of experts, and derives an effective parameter count along which routed and dense models scale alike."
review: draft
---

## What it shows

- A scaling law for the validation loss of a routed language model that is bilinear in the logarithm of the dense model size `N` and in the logarithm of a saturating transform of the number of experts `E` (Eq. 1): the loss falls as a power law in both, and the log-log slope in the number of experts falls as the model grows, so the benefit of adding experts diminishes with scale.
- The law fits 168 models of three routing techniques — Sinkhorn-BASE, hash routing and routing trained by reinforcement learning — across six dense sizes and expert counts from 2 to 512, including models of up to 200 billion parameters, over five orders of magnitude of size.
- A change of variables from the pair `(N,E)` to the inference cost `F` and the parameter utilization ratio `P/F` gives one law shared across the number of experts executed per token and the frequency of routed layers (Eq. 2).
- An effective parameter count `\bar{N}`, the size of a dense model with the same predicted loss, along which routed and dense models alike follow one power law; it implies a cutoff size beyond which routing does not improve on a dense model of the same size at this fixed token count (Eq. 11 and Eq. 13).
- The fitted coefficients give a quantitative comparison of the three routing techniques, and the authors recommend routing for dense models of up to 1.3 billion parameters, with 64 to 128 experts and top-1 routing.

## Limits

- Every model was trained for 130 billion tokens whatever its size, so the coefficients hold at that token count. The paper says this in Section 2.1 and returns to it in Appendix F, which reports that its models have not converged, that the exponent in the number of experts is not constant over training, and that the two-term law it reproduces as Eq. (31), due to Kaplan et al., does not describe its learning curves.
- The exponents that set the cutoff are slopes in a log-log plot: the paper says that an error in the second decimal place of one of them shifts the predicted cutoff by orders of magnitude (Appendix G).
- The laws are fits to a validation loss, not theorems, and the paper gives no derivation of its coefficients. The individual coefficients of zero-shot transfer vary from task to task (Appendix E).
- The note records the author list of the arXiv version, 2202.01169. The published version, PMLR 162:4057-4086, replaces Katie Millican with Marc'Aurelio Ranzato before Jack Rae, spells three names differently (Diego De Las Casas, George Bm Van Den Driessche, Matthew J Johnson), and otherwise has the same names in the same order.
