---
type: paper
title: "Explaining grokking through circuit efficiency"
authors: ["Vikrant Varma", "Rohin Shah", "Zachary Kenton", "János Kramár", "Ramana Kumar"]
year: 2023
venue: arXiv preprint
arxiv: "2309.02390"
summary: "Explains grokking by a slowly learned generalising circuit that needs less parameter norm per logit than a memorising one, and tests two consequences: a critical dataset size and the loss of generalization on small subsets."
review: draft
---

## What it shows

- It names three ingredients that it argues are sufficient for grokking: a generalising and a memorising family of circuits that both fit the training set, a generalising family that needs less parameter norm for the same loss, and slower learning of the generalising family (Section 3). A constructed example with two fixed lookup tables and learned scalar weights groks with all three and does not when the second or the third is removed (Section 3, Figure 2).
- In one-layer transformers on addition modulo 113, networks trained on random labels need more parameter norm for a given logit as the training set grows; networks that generalise need the same norm at every size tested (Section 5.1, Figure 3).
- A network trained to perfect test accuracy on all pairs and then trained further on a small subset falls back to poor test accuracy, and the size at which this happens does not move with weight decay. The authors call this `ungrokking` (Section 5.2, Figure 4), and see it on nine further tasks (Appendix A, Figure 8).
- With 1500 to 2050 training examples some runs settle at middling test accuracy long after fitting, which the authors call `semi-grokking`: at least 6 of 200 runs show it clearly at the end of training (Section 5.3, Figure 5).
- In a model in which several circuits with identical training logits are added with learned weights, the minimiser of the regularised loss puts either all weight on the most efficient circuit or more weight on the more efficient ones, depending on how the logits scale with the parameters (Appendix D, Theorem D.4).

## Limits

- The explanation relies on weight decay, and grokking has been observed without it. The authors call their explanation incomplete for this reason, and suggest that the implicit regularisation of gradient descent may play the same part (Section 7).
- It relies on there being no circuits between the memorising and the generalising cluster (Section 7).
- The critical dataset size is called an oversimplified concept: starting from a generalising network, middling accuracy appears at less than half the size that a run from random initialization needs (Appendix A.2).
- The measures that split a network into its two circuits overestimate the generalising one and underestimate the memorising one (Appendix A.3 and Appendix B).
- All experiments use one architecture and small algorithmic tasks, and why the generalising circuit is learned slowly is not explained.
