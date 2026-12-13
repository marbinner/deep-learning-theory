---
type: paper
title: "Scale-invariant Feature Extraction of Neural Network and Renormalization Group Flow"
authors: [Satoshi Iso, Shotaro Shiba, Sumito Yokoo]
year: 2018
venue: "Physical Review E 97, 053304"
arxiv: "1801.07172"
doi: 10.1103/PhysRevE.97.053304
summary: Trains a restricted Boltzmann machine on samples of the two-dimensional Ising model at many temperatures and shows that the flow of the trained weights runs towards the critical temperature, opposite to the renormalization-group flow.
review: draft
---

## What it shows

- A restricted Boltzmann machine trained unsupervised on spin configurations of the two-dimensional Ising model at temperatures from 0 to 6, on 10 by 10 lattices, generates a flow of configurations along which the measured temperature approaches the critical temperature 2.27 from both below and above, so the critical point is a stable fixed point of the flow, for hidden layers of at most 100 units, that is, at most as many hidden as visible neurons (Sections 2 and 3).
- This behaviour is opposite to the flow of the Ising model under the renormalization group, which moves away from the critical point in both directions; the authors state it as a result that differs from the naive expectation that the machine flow should agree with the RG flow (Sections 1 and 3).
- For hidden layers of 225 and 400 neurons, more than the visible layer, the flow approaches the critical temperature for about ten iterations and then passes it and runs away to high temperature (Sections 3 and 4).
- The analysis of the weight matrices in Sections 4 and 5 supports the paper's two conjectures: that the scale-invariant configurations at the critical temperature stabilise the flow of a type V RBM, and that a hidden layer larger than the visible one learns too much irrelevant noise.

## Limits

- The results are for the two-dimensional nearest-neighbour Ising model on 10 by 10 lattices, with the temperature measured by a separately trained supervised network (Sections 2 and 3).
- The flow studied is the reconstruction flow of a single trained machine, not the flow of a stacked deep network; the paper does not test the identification of layers of a deep network with steps of the RG (Sections 2 and 3).
- The statement that the critical temperature is an attractor of the flow is numerical, and the paper's own explanation of it is two conjectures rather than a proof (Sections 4 and 5).