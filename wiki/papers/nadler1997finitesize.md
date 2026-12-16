---
type: paper
title: "Finite size scaling in neural networks"
authors: [Walter Nadler, Wolfgang Fink]
year: 1997
venue: "Physical Review Letters 78 (3), 555-558"
arxiv: "cond-mat/9611027"
doi: 10.1103/PhysRevLett.78.555
summary: "Finite-size scaling of the fraction of storable pattern sets in single-layer and tree-like committee and parity perceptrons, with the critical storage capacity and the scaling exponent of binary coupling perceptrons."
review: draft
---

## What it shows

> [!notation]
> - $N$ — the number of input neurons of the perceptron. The source writes it `N`.
> - $\alpha$ — the load: the number of stored patterns per input neuron, $\alpha = p/N$ in the source's notation.
> - $P(\alpha, N)$ — the fraction of input–output relations of relative size $\alpha$ that a perceptron of $N$ input neurons can store. The source writes it `P(α,N)`.
> - $\nu$ — the finite-size scaling exponent.

- The fraction $P(\alpha,N)$ of input–output relations of relative size $\alpha$ that a finite perceptron of $N$ input neurons can store goes from one to zero smoothly, and for the single-layer perceptron with continuous couplings and Gaussian patterns the exact finite-size curve crosses the curves of every other size at the critical storage capacity $\alpha_{\mathrm{c}} = 2$, and collapses on one scaling function under the rescaling $(\alpha - \alpha_{\mathrm{c}}) N^{1/\nu}$ with exponent $\nu = 2$ (equations 3-6).
- For single-layer perceptrons with binary (Ising) couplings and Gaussian patterns, enumeration of all couplings up to $N = 30$ puts $\alpha_{\mathrm{c}} \approx 0.8$ and $\nu \approx 1.7$, with a scaling function whose value at the transition is near $0.7$ rather than one half.
- For tree-like committee and parity machines with binary couplings, up to five hidden units, the curves scale in the same way: $\alpha_{\mathrm{c}}$ grows with the number of hidden units and the exponent $\nu$ falls with it, to $1.28(0.06)$ at three hidden units and $1.15(0.08)$ at five for the committee machine, and to values around one for the parity machine (Table 1).
- Because the value of the scaling function at the transition differs from one half and $\nu$ differs from one, the load at which half the pattern sets are storable has to be extrapolated to the thermodynamic limit nonlinearly in $1/N$ (equation 7).

## Limits

- The results are simulations and one exact finite-size formula for a single-layer perceptron with continuous couplings; the values of $\alpha_{\mathrm{c}}$ and $\nu$ for the binary-coupling committee and parity machines are read off data collapse and enumeration up to $N = 30$, not derived, and the paper reports no analytical result for those models.
- The architecture is the tree-like committee machine, each hidden unit reading its own block of $N/K$ inputs, with binary couplings; it is not the fully connected committee machine of [[aubin2019committee]], and its teacher is not a teacher: the task is the storage of random patterns.
- The paper's comparison of its $\alpha_{\mathrm{c}} \approx 0.8$ for the single-layer binary perceptron with the one-step replica-symmetry-breaking value $0.833$ is a discrepancy the paper reports and does not resolve.
