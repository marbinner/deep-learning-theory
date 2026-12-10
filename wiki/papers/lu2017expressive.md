---
type: paper
title: "The Expressive Power of Neural Networks: A View from the Width"
authors: ["Zhou Lu", "Hongming Pu", "Feicheng Wang", "Zhiqiang Hu", "Liwei Wang"]
year: 2017
venue: "Advances in Neural Information Processing Systems 30 (NIPS 2017)"
arxiv: "1709.02540"
summary: "Proves that width-(n+4) ReLU networks approximate every Lebesgue-integrable function of n variables in L1, that width n cannot, and gives a polynomial width-efficiency lower bound."
review: draft
---

## What it shows

- **A width-bounded universal approximation theorem.** Theorem 1 states that for every Lebesgue-integrable real-valued function of $d$ variables and every positive accuracy there is a fully connected ReLU network of width at most $d+4$ whose output is within that accuracy of the function in L1 on the whole Euclidean space (Section 3).
- **The phase transition at the input dimension.** Theorem 2 states that a ReLU network of width at most the input dimension cannot approximate a function whose support has positive measure, except trivially, in L1 on the whole Euclidean space. Theorem 3 states that on the cube of side two centred at the origin, a continuous function that is not constant along any direction has a positive L1 distance from every ReLU network of width at most the input dimension minus one (Section 3).
- **A width-efficiency lower bound.** Theorem 4 exhibits a depth-three ReLU network of width $2k^2$ that no ReLU network of width at most $k^{3/2}$ and depth at most $k+2$ with bounded parameters approximates in L2 to a constant accuracy, for every $k$ at least the input dimension plus four (Section 4).
- **Experiments.** Section 4.1 reports that narrow networks whose size exceeds the polynomial lower bound by a constant factor approximate wide, shallow networks to high accuracy.

## Limits

- The width in Theorem 1 is $d+4$, not the smallest possible: Theorem 1 is an upper bound and Theorem 2 excludes width $d$, so the minimum lies between $d+1$ and $d+4$, the interval that [[park2020minimum]] states in its Section 1.
- Theorem 1 approximates Lebesgue-integrable functions in L1 on the whole Euclidean space, not continuous functions in the uniform norm on a compact set; Theorem 3 is the compact-domain statement, and it is a lower bound.
- The construction of Theorem 1 has depth growing with the accuracy and the target, and the weights are chosen freely; nothing is said about training.
- The paper's width counts the input coordinates, which are carried through the network; the hidden layers of the construction have $d+4$ units.
