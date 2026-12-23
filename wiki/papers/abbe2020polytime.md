---
type: paper
title: "Poly-time universality and limitations of deep learning"
authors: [Emmanuel Abbe, Colin Sandon]
year: 2020
venue: "arXiv preprint"
arxiv: "2001.02992"
summary: "Proves that for each learning algorithm of polynomial time there is a network of polynomial size, with a designed start, that SGD trains to the same accuracy up to a vanishing loss. Noisy gradient descent on large batches lacks this."
review: draft
---

## What it shows

- **Setting.** The inputs are strings of $d$ bits and the labels are bits. The target function is drawn from a distribution, and the inputs are independent draws from another. An algorithm learns this pair of distributions with accuracy $\alpha$ if, after its samples, it gives the right label on a new input with probability at least $\alpha$, also over the draw of the target function. A network is a weighted directed graph without cycles, with one activation function. Its weights before the training belong to it.
- **Theorem 1.** Let some algorithm learn the pair with accuracy $\alpha$ from a polynomial number of samples in polynomial time. Then there are a network of polynomial size, a learning rate and a polynomial number of samples such that SGD on this network learns the pair with accuracy $\alpha-o(1)$ as $d$ grows. Every input is extended by two random bits.
- **What the proof uses** (Theorem 17 and Section 6.1). SGD takes one new sample in each step, and the loss is the squared error. The activation is designed for the purpose: it is $x^3$ between $-1$ and $1$, and constant above $\frac32$ and below $-\frac32$.
- **How the network works.** It carries out the algorithm. A circuit is built from units that always sit where the activation is constant, so that its weights never change. Each bit of memory is the sign of a weight, and a gradient step flips it when the network's answer is wrong and the circuit asks for the change. During the learning phase the network answers with a random bit, so on average it learns from every second sample. For an algorithm without randomness it needs about twice as many samples as the algorithm (Remark 15).
- **What the start depends on.** The network and its start are made for the algorithm, and not for the target function that is drawn. Remark 16 gives one network for every constant $c$ that learns each pair that some algorithm learns from $d^c$ samples with $d^c$ time for each: it carries out a search over short algorithms.
- **Theorem 2** has the same conclusion if every weight is changed in every step by a small perturbation, of a size inverse to a polynomial. Its network has another activation and other memory units.
- **Theorem 3 and Corollary 1** are the contrast. Gradient descent on batches with Gaussian noise, for any network and any start, does not learn a pair with balanced labels whose cross-predictability for this batch size falls faster than every polynomial, if the size of the network, the number of steps, the learning rate, the range of the gradients and the inverse of the noise are polynomial. Parities are an example.

## Limits

- The network is built to carry out one given algorithm. The theorem says nothing about usual networks, about random starts, or about a run of SGD on another given network. The authors call the choices "in many ways unreasonable": the activation is not used in practice, and the learning rate is so high that it keeps overshooting the minima (Section 6.3). With this activation the construction has at least $10^{79}$ spare units of memory (Remark 14).
- The claim is about accuracy up to $o(1)$, averaged over the target functions, with new samples in every step.
- Theorem 1 names a learning rate that tends to zero. The construction does not have this: its learning rate grows with the size of the circuit (Lemma 10 and Remark 15). Theorem 17, which restates Theorem 1 with the proof, only says that the learning rate is positive.
- What is said here was read in version 1 on arXiv, of January 2020, the only one at the time: Sections 1, 2.1, 2.2, 6.1 and 6.3 completely. Of Sections 2.3 and 6.2 the statements named here were read, and none of the proofs of the negative results.

> [!notation]
> - $\alpha$ — the accuracy: the probability of the right label on a new input.
> - $c$ — the exponent in the bound on the samples and on the time for each sample.
