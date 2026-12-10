---
type: paper
title: "Why and when can deep-but not shallow-networks avoid the curse of dimensionality: A review"
authors: [Tomaso Poggio, Hrushikesh Mhaskar, Lorenzo Rosasco, Brando Miranda, Qianli Liao]
year: 2017
venue: International Journal of Automation and Computing
arxiv: "1611.00740"
doi: 10.1007/s11633-017-1054-2
summary: Reviews theorems that shallow networks need exponentially many units in the input dimension for smooth targets, while deep networks with a compositional architecture avoid the curse for compositional targets.
review: draft
---

## What it shows

- For a target with a bounded number of derivatives in many variables, a shallow network with an infinitely differentiable non-polynomial activation reaches a given accuracy with a number of units that is a power of the inverse accuracy, the exponent being the number of variables over the order of smoothness, and this is the best possible for the class (Theorem 1). The source names the exponential dependence on the dimension the curse of dimensionality (Section 3.3).
- For a target that is a binary tree of constituent functions of two variables with the same number of bounded derivatives, a deep network with the same tree architecture reaches the accuracy with a number of units that is a power of the inverse accuracy whose exponent no longer contains the number of input variables (Theorem 2).
- A comparison of the approximation and estimation errors of shallow and deep networks gives an excess expected error that falls as a power of the number of samples for shallow networks, with an exponent that depends on the number of variables, and faster for deep compositional networks (Section 8, Eqs. (35) and (36)). The source calls this a comparison "derived" under the assumption that training finds the optimum parameters.

## Limits

The theorems are about the existence of weights for a target, not about training. The exponential gain of deep networks is stated for targets whose compositional structure the deep architecture represents, and the source emphasizes that weight sharing is not the reason for it, locality of the constituent functions is (Section 1). The sample-complexity comparison of Section 8 is a heuristic calculation on top of a classical generalization bound, not a theorem, and the source says it holds under the assumption that training finds the optimum parameters (Section 8).
