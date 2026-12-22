---
type: paper
title: "Provable Learning of Random Hierarchy Models and Hierarchical Shallow-to-Deep Chaining"
authors: ["Yunwei Ren", "Yatin Dandi", "Florent Krzakala", "Jason D. Lee"]
year: 2026
venue: "Conference on Learning Theory (COLT) 2026"
arxiv: "2601.19756"
summary: Proves that a deep convolutional network matched to the tree of a random hierarchy model and trained one layer at a time learns it from a number of samples polynomial in the input length.
review: draft
---

## What it shows

- Proves that a convolutional network with as many layers as the hierarchy has levels, whose patches follow the tree and whose layers are trained one after the other from the input upwards, learns the labels of a random hierarchy model with uniform, unambiguous rules. The number of samples is at most the number of rules per symbol to the power of the depth, times a polynomial in the small parameters of the model, divided by the square of the strength of the signal (Theorem 4.1).
- Verifies the condition of the theorem for rules that are drawn at random with the marginal of the first symbol kept uniform, when the vocabulary the number of rules per symbol and the branching factor are of the order of the logarithm of the input length; the number of samples is then polynomial in the input length (Proposition B.1 and the remark after Theorem 4.1).
- States an informal principle, called shallow-to-deep chaining, for when training layer by layer suffices: the output is correlated with the lower parts of the target, the signal that a lower layer receives is clean in the sense that the layer does not overfit the higher part, and fitting the lower part also gives features that the next layer can use (Informal Principle 1.2).
- Contrasts the principle with [[allen2020backward]], where the second condition fails and the lower layers have to be corrected after the higher ones have been trained (Section 1.1).
- Sketches a second application of the principle, on a Boolean target (Appendix C).

## Limits

- The learner knows the branching factor of the tree, and its patches are those of the tree (Section 2.2).
- Each layer is a fixed random feature map followed by a trained matrix. It is trained alone, on fresh samples, to predict the label from the first patch of its level, which is a convex problem; the layers above it are ignored in the meantime (Section 2.3).
- All rules of a symbol are equally likely, and all symbols of a level have the same number of rules (Definition 2.2 and Assumption 4.1).
- There is no lower bound for a shallow network. The paper refers to the heuristic and measured one of [[cagnetta2023how]] (remark after Theorem 4.1).
