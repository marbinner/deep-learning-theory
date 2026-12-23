---
type: paper
title: "Exponentially many local minima for single neurons"
authors: [Peter Auer, Mark Herbster, Manfred K. Warmuth]
year: 1995
venue: "Advances in Neural Information Processing Systems 8 (NIPS 1995), 316–322"
url: "https://proceedings.neurips.cc/paper/1995/hash/3806734b256c27e41ec2c6bffa26d9e7-Abstract.html"
summary: "Constructs training sets for which the squared loss of one logistic neuron has a number of local minima that grows exponentially with the dimension of the input, and names a loss for each increasing activation that is convex."
review: draft
---

## What it shows

One neuron computes $\varphi(w\cdot x)$ for an input $x\in\mathbb{R}^d$. The paper calls the activation $\varphi$ the transfer function. The error is the sum of a loss over $n$ examples.

- **Many minima (Theorem 3.4).** Let the loss as a function of $w\cdot x$ be continuous and bounded, and let it be zero only for the right output. The activation is not constant. The squared loss with a bounded activation such as the logistic function is an example. Then for every $n$ there are $n$ examples for which the error has $\lfloor n/d\rfloor^d$ different local minima.
- **The idea.** A bounded loss is flat for large $|w\cdot x|$. A new example with a very large input changes the error only near $w=0$ and by a constant elsewhere. It adds a new minimum and keeps the old ones (Lemma 3.2). For $d$ dimensions one takes such examples along each axis. A footnote says that there is a parallel proof with arbitrarily small inputs.
- **With a bias (Theorem 4.1)** there can be $\lfloor n/2d\rfloor^d$ local minima, for example with the squared loss and the logistic function or the hyperbolic tangent. The proof is not in the paper.
- **Labels of a neuron (Theorem 5.1).** Let some weights fit all examples, let the activation be monotone, and let the loss not fall when the output moves away from the right one. Then the error does not fall along any straight line that leads away from these weights. For a strictly monotone activation and the squared loss it follows that every local minimum has the error zero. With a flat part in the activation there can be flat regions with a positive error.
- **The matching loss (Section 1).** For each increasing differentiable activation there is a loss for which the error of one neuron is convex. For the logistic function it is the cross-entropy.

## Limits

- The training sets are made for the purpose, and no weights fit all their examples. The authors leave open whether natural data has exponentially many minima.
- The theorems count minima. They say nothing about the path of gradient descent or about the rest of the landscape.
- What is said here was read in the seven pages of the proceedings, all of them. The longer technical report was not read.
