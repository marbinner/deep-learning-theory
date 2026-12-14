---
type: paper
title: "The Role of Permutation Invariance in Linear Mode Connectivity of Neural Networks"
authors: [Rahim Entezari, Hanie Sedghi, Olga Saukh, Behnam Neyshabur]
year: 2022
venue: "International Conference on Learning Representations (ICLR 2022)"
arxiv: "2110.06296"
summary: Conjectures that SGD solutions are linearly mode connected once the permutation symmetry of hidden units is taken into account, proves it for a wide one-hidden-layer ReLU network at random initialization, and probes it empirically.
review: draft
---

## What it shows

- Defines the loss barrier along a linear path as the largest excess of the loss over the linear interpolation of the endpoint losses (Equation 1), and observes that barriers between independently trained networks rise with depth and fall with width (Section 2).
- States Conjecture 1: there is a width above which most SGD solutions belong to a set whose elements can be permuted so that the loss barrier between any two permuted elements is near zero (Section 3.2).
- Proves Theorem 3.1: for a one-hidden-layer ReLU network whose weights are uniform on intervals set by the input dimension and the width, two independent random initializations can be permuted so that the function at every input of norm $\sqrt{d}$ along the linear interpolation differs from the interpolation of the two functions by $\tilde{O}(m^{-1/(2d+4)})$, with probability $1-\delta$ (Section 3.3 and Appendix D).

> [!notation]
> - $\delta$ — the failure probability of the theorem.
- Compares the barriers between real SGD solutions with those between random permutations of one solution, over more than 3000 trained networks of four architecture families on four datasets, and reports that the two agree across width, depth, dataset and seed (Section 4).
- Searches for a barrier-reducing permutation by simulated annealing; the search reduces the barrier on MNIST and SVHN for shallow networks but not for deep VGG and ResNet models (Section 4.2).

## Limits

The theorem is about random initialization, not about trained networks, and the paper says so; extending it to the NTK regime is left open. The conjecture is not proved, and the empirical case for it rests on the similarity between real solutions and random permutations of one solution rather than on finding a permutation for each pair. The search over permutations is limited by its cost, and the paper reports that it fails to lower the barriers of VGG and ResNet models. All experiments are on image classification; natural language is named as future work.
