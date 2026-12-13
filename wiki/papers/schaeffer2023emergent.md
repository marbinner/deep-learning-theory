---
type: paper
title: "Are Emergent Abilities of Large Language Models a Mirage?"
authors: [Rylan Schaeffer, Brando Miranda, Sanmi Koyejo]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2304.15004"
doi: "10.52202/075280-2425"
summary: Argues that the reported emergent abilities of language models come from the researcher's choice of a nonlinear or discontinuous metric rather than from changes in model behaviour with scale.
review: draft
---

## What it shows

- The paper presents an **alternative explanation** for claimed emergent abilities: for a fixed task and model family, emergent abilities appear because of the researcher's choice of metric, not because of fundamental changes in model behaviour with scale. Nonlinear or discontinuous metrics produce apparent emergent abilities; linear or continuous metrics produce smooth, continuous, predictable changes (Abstract and Section 1).
- A simple mathematical model derives the effect: if the per-token cross-entropy loss falls as a power law in the number of parameters, then the probability of selecting the correct token rises to 1 with scale, and a metric that requires $L$ tokens to all be correct raises this probability to the $L$-th power, so that a smooth change in the loss appears as a sharp change in the metric (Section 2). Three interpretable factors are named: a metric that nonlinearly or discontinuously scales the per-token error rate, insufficient resolution to estimate the performance of smaller models (resolution set by the test dataset size), and insufficiently sampling the larger parameter regime.
- On two arithmetic tasks (2-digit multiplication, 4-digit addition), the InstructGPT/GPT-3 family shows apparent emergent ability under accuracy, but changing to the linear metric token edit distance on the same outputs gives smooth, continuous, predictable improvement with scale (Section 3, Figure 3). Increasing the resolution of the measurement by generating additional test data reveals above-chance accuracy for every model in the family, and accuracy falls approximately geometrically with the target string length, as the metric model predicts (Section 3, Figure 4).
- A meta-analysis of BIG-Bench finds that **emergent abilities appear only for specific metrics, not task–model-family pairs**: of the 39 preferred BIG-Bench metrics, at most 5 display emergence by the emergence score of prior work, the hand-annotated task–metric–model-family triplets reveal emergence under 4 of them, and two metrics, Multiple Choice Grade and Exact String Match, account for more than 92% of claimed emergent abilities (Section 4, Figure 5).
- LaMDA's emergent abilities on the discontinuous Multiple Choice Grade disappear when the metric is changed to the continuous Brier Score (Section 4, Figure 6).
- Emergent abilities can be **induced** in vision tasks by the choice of metric: shallow nonlinear autoencoders trained on CIFAR-100 show smoothly decreasing mean squared reconstruction error but a sharp "emergent" reconstruction ability under a newly defined metric that counts the test examples whose squared reconstruction error falls below a threshold, and autoregressive transformers classifying Omniglot characters show a seemingly emergent classification ability when accuracy is redefined as classifying all images of a sequence correctly (Section 5, Figures 7 and 8).
- The authors state that nothing in the paper should be interpreted as claiming that large language models cannot display emergent abilities; the message is that previously claimed emergent abilities might likely be a mirage induced by researcher analyses (Section 7).

## Limits

- The mathematical model assumes that the per-token cross-entropy falls as a power law in the number of parameters and that the tokens are scored independently; the paper notes that the independence assumption is not true but that the approximation yields results qualitatively matching the observed emergence claims (Section 2, footnote 1).
- The analysis of the InstructGPT/GPT-3 family is limited to two arithmetic tasks and to a model family that is publicly queryable; other families are analysed only through published results (Section 4).
- The paper does not claim that all emergence is a metric artefact: it says that emergent abilities may be creations of the researcher's choices "on the specific task", and that its alternative explanation is one explanation among others (Section 7).