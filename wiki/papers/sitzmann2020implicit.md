---
type: paper
title: "Implicit Neural Representations with Periodic Activation Functions"
authors: [Vincent Sitzmann, Julien N. P. Martel, Alexander W. Bergman, David B. Lindell, Gordon Wetzstein]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020)"
arxiv: "2006.09661"
summary: Introduces SIRENs, networks with the sine as activation for implicit neural representations, and shows they represent signals and their derivatives and solve the Poisson, Eikonal, Helmholtz and wave equations.
review: draft
---

## What it shows

- Introduces the sine as an activation function for implicit neural representations, applied component-wise after the affine map of each layer, and names the resulting networks sinusoidal representation networks or SIRENs (Section 3.1, Equation 4; [[Sine activation]]).
- Observes that any derivative of a SIREN is itself a SIREN, since the derivative of the sine is a cosine, a phase-shifted sine (Section 3.1).
- Analyzes the distribution of activations through a SIREN, showing the output of a sine neuron with uniform input is arcsine distributed when the weights span at least half a period, and proposes drawing each weight of a layer with $n$ inputs uniformly from an interval whose half-width is $\sqrt{6/n}$, with a first-layer frequency of $30$, so that the input to each sine is standard normal and the frequency grows slowly (Section 3.2).
- Shows SIRENs represent images, video, sound and their derivatives, fit signed distance functions, solve the Poisson, Helmholtz and wave equations and full-waveform inversion, and admit priors learned by hypernetworks (Sections 4.1-4.4).

## Limits

The paper does not state approximation guarantees for the sine activation itself, does not analyze training dynamics, and its claims about derivatives are demonstrated on the examples of its experiments; the formalization of the distribution of output frequencies is left to future work (Section 3.2).
