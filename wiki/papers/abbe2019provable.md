---
type: paper
title: "Provable limitations of deep learning"
authors: [Emmanuel Abbe, Colin Sandon]
year: 2018
venue: "arXiv preprint"
arxiv: "1812.06369"
summary: Proves that descent algorithms with limited memory per sample, or run with enough randomness, fail to learn random parities and other low-cross-predictability distributions that other algorithms learn efficiently.
review: draft
---

## What it shows

- A measure called cross-predictability controls when a descent algorithm fails: it is the expected squared correlation between two independently drawn target functions, and random parities of superconstant support have a cross-predictability that is super-polynomially small (Section 1.4, Eq. (1)).
- Stochastic gradient descent on a polynomial-size network, with $O(\log n)$ bits per weight, at most $c_{\mathrm{p}}^{-1/24}$ steps and $o(\lvert\log c_{\mathrm{p}}\rvert/\log n)$ weights updated per step, fails to learn any function distribution of cross-predictability $c_{\mathrm{p}}=o(1)$ to accuracy $1/2+\varepsilon$ (Theorem 1).
- Specialized to parities, this gives failure of bounded-memory stochastic gradient descent after $2^{n/24}$ steps with $o(n/\log n)$ weights updated per step (Remark 2).
- Gradient descent with fewer than $2^{n/10}$ steps, learning rate at most $2^{n/10}$, Gaussian noise of variance at least $2^{-n/10}$ and overflow range of at most $2^{n/10}$ fails to learn parities to accuracy $1/2+2^{-n/10}$ (Theorem 2).
- The failure is a property of the algorithm, not of the information in the data: a random parity is learnable in polynomial time by Gaussian elimination from $n+\Omega(\log n)$ samples (Section 1.1).

> [!notation]
> - $c_{\mathrm{p}}$ — the cross-predictability of the target distribution: the expected squared correlation between two independently drawn targets.
> - $\varepsilon$ — the advantage over chance: the statement says the algorithm's accuracy stays at most $1/2+\varepsilon$.

## Limits

- The theorems restrict the algorithm: bounded memory per sample and a bounded number of updated weights in Theorem 1, or a noisy full-batch gradient with a bounded number of steps and an overflow range in Theorem 2. The paper claims that exact stochastic gradient descent with a careful polynomial-time initialization can learn parities, with the proof deferred to a later version (Sections 1.1, 2.3 and 7), so the results do not say that no gradient method learns them.
- The results are asymptotic in the input dimension $n$, and the allowed number of steps in Theorem 2 is exponential in $n$, so they do not give a practical training-time bound at a fixed size.
- The paper's negative results are for function distributions, not for a single fixed target chosen independently of the algorithm; the guarantee is that a random target from the distribution is not learned with non-negligible probability.
