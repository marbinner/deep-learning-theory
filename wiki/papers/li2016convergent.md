---
type: paper
title: "Convergent Learning: Do different neural networks learn the same representations?"
authors: ["Yixuan Li", "Jason Yosinski", "Jeff Clune", "Hod Lipson", "John Hopcroft"]
year: 2016
venue: "International Conference on Learning Representations (ICLR) 2016"
arxiv: "1511.07543"
summary: Compares the units of four AlexNet-derived networks trained from different initializations on ImageNet and finds that some features are relearned while others are not.
review: draft
---

## What it shows

- Four networks of the same AlexNet-derived architecture, trained from four random initializations on ILSVRC 2012 and reaching top-1 accuracies of 58.65% to 58.84%, are aligned unit by unit by correlating their activations over the validation set (Section 2).
- Under both a semi-matching and a one-to-one bipartite matching of units by correlation, the most correlated pairs are near-perfect counterparts, while the least correlated units are features that one network learned and the other did not learn in a single unit (Section 3.1, Figures 2 and 3).
- The fraction of `conv1` units of one network with no counterpart in the other above a correlation of $0.5$ is 17%, rising to 37% for `conv2`, 63% for `conv3` and 92% for `conv4`, and falling to 75% for `conv5`; the average matched correlation is highest in `conv1` and `conv5` and lowest in the middle layers (Section 3.1, Section 4, Figure 4).
- Replacing correlation by an estimate of mutual information gives qualitatively the same alignment: seven of the eight best matched pairs of `conv1` units are unchanged (Section 3.2).
- A linear mapping layer from one network's layer to the other's, trained with an L1 penalty, predicts units of `conv1` and `conv2` almost as well as a dense map at penalties of $10^{-3}$ and below; at a penalty of $10^{-2.6}$ the `conv1` map uses an average of 4.7 nonzero weights per predicted unit, and at $10^{-3}$ the `conv2` map uses 2.5, so a unit of one network is predicted by a few units of the other (Section 4, Table 1).
- The authors conclude that some features are learned reliably in several networks, that units span low-dimensional subspaces that are common across networks while the basis vectors are not, that the code is a mix of local and slightly distributed, and that the mean activation values of units across networks converge to an almost identical distribution (Section 5).

## Limits

- One architecture, one dataset (ILSVRC 2012), four networks, and comparisons only between units of the same layer.
- The sparse-prediction analysis is reported for `conv1` and `conv2` only: the mapping layers of `conv3` to `conv5` performed poorly even without regularization, for reasons the authors say they do not fully understand (Section 4).
- The conclusions about shared subspaces are drawn from clustering the learned sparse weight matrix, a greedy procedure the authors note can be suboptimal (Section 4).
