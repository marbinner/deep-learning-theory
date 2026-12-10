---
type: paper
title: "Jamming in Multilayer Supervised Learning Models"
aliases: [franz2019jamming, jamming of multilayer networks, sphere universality class, isostaticity of neural networks]
summary: Studies shallow multilayer networks learning random associations as constraint-satisfaction models and shows that whenever jamming is isostatic the sphere universality class is recovered.
authors: ["Silvio Franz", "Sungmin Hwang", "Pierfrancesco Urbani"]
year: 2019
venue: "Physical Review Letters 123, 160602"
arxiv: "1809.09945"
doi: 10.1103/PhysRevLett.123.160602
url: https://arxiv.org/abs/1809.09945
review: draft
---

A statistical-mechanics paper that cites [[geiger2019jamming]] for the contrast between shallow and deep machines: the Franz paper notes that the contemporaneous Geiger paper finds hypostaticity and a different universality class for fully learnable deep networks.

## What it shows

The paper studies multilayer neural networks learning random associations, in three versions: committee machines, parity machines and rectified linear unit machines, and shows that whenever their jamming is isostatic the critical exponents are those of the jamming of spheres; for the committee machine isostaticity holds only above the replica-symmetry-breaking transition at $\alpha_{\mathrm{RS}} \approx 1.75$. At jamming, when the pressure vanishes, the contact number approaches the isostatic value $z=1$, and the force and gap distributions follow power laws with the sphere exponents. The analysis identifies a dimensional reduction mechanism that leads to a scaling regime identical to the one of infinite-dimensional spheres, which the authors suggest could explain the universality observed in finite dimensions. For the committee machine, isostaticity holds only above a replica-symmetry-breaking transition, at a load $\alpha_{\mathrm{RS}} \approx 1.75$, and hypostaticity below it; for the parity and rectified linear unit machines, jamming is isostatic at all the tested loads.

> [!notation]
> - $z$ — the contact number: the number of unsatisfied constraints per weight, which is isostatic at $z = 1$.
> - $\alpha$ — the load: the number of constraints per weight.
> - $\alpha_{\mathrm{RS}}$ — the load at which the replica-symmetry-breaking transition of the committee machine sits.

## Limits

The results are for shallow multilayer networks, one hidden layer, in the limit of large widths, and for random associations rather than structured data; the paper does not study deep networks, and the exponents it computes are those of the sphere class, not of the hypostatic class the Geiger papers find for deep machines.
