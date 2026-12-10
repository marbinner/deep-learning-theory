---
type: paper
title: "Transition to chaos in random neuronal networks"
authors: [Jonathan Kadmon, Haim Sompolinsky]
year: 2015
venue: "Physical Review X 5(4), 041030"
arxiv: "1508.06486"
doi: 10.1103/PhysRevX.5.041030
summary: Derives the dynamic mean-field theory of rate-based random neuronal networks with several populations, locates the transition from a fixed point to chaos, and works out its critical properties.
review: draft
---

## What it shows

- Studies rate-based networks of `P` populations of `N` neurons with randomly diluted or Gaussian connections; in the dilute network every nonzero connection equals `J_kl/sqrt(K)`, so the connections have variance `(1-K/N)J_kl^2/N = g_kl^2/N`, with `g_kl^2` defined by Eq. (6); each population may be excitatory or inhibitory (Section II).
- Derives the stability conditions of a fixed point: stability against local perturbations is decided by the eigenvalues of the matrix `M_{kl} = g_{kl}^2 <(\phi')^2>`, and an instability of that kind signals a transition to asynchronous chaos (Section III.3, Eqs. (22) and (23)).
- Derives the dynamic mean-field equations for the chaotic state, in which the local-field autocorrelations obey a closed self-consistent equation (Section IV, Eqs. (25) and (26)).
- Solves the single inhibitory population with a threshold-linear transfer function and finds a transition at `g_c = sqrt(2)` (Section V.1 and V.3).
- Shows that for a threshold power-law transfer function `phi(x) = [x]_+^nu` no stable fixed point exists for `nu <= 1/2`, so the network is either chaotic or its activity diverges at any finite gain (Section V.2, Eq. (48)).
- Derives the critical behavior near the onset: the relaxation time scales as the inverse square root of the distance from the critical gain and the largest Lyapunov exponent grows linearly in it (Section VII.1, Eqs. (62) to (64)).
- Argues that the same critical behavior holds for several populations, and reports simulations of excitatory-inhibitory networks (Section VII.2, Figure 10).
- Extends the analysis to spiking networks with slow synapses, where a sharp transition from stationary firing to slow chaotic rate fluctuations emerges when the synaptic time constant is long compared with the mean inverse firing rates, and a smooth crossover when it is finite (Section VIII).

## Limits

- The dynamic mean-field theory is a large-`N` theory whose derivation assumes Gaussian statistics of the local fields; the paper calls the direct rigorous proof of the reality of the ground-state energy missing (Section IV).
- The explicit critical exponents are derived for threshold power-law transfer functions and checked numerically, not proved for a general transfer function (Section VII.1).
- The paper states its results for rate dynamics and for a spiking model with slow synapses, not for trained recurrent networks or for gated recurrent architectures.
- The numerical simulations are at `N` of a few thousand and over a finite time, so they test the mean-field predictions rather than establish the infinite-`N` limit (Section V.5 and Figure 8).
