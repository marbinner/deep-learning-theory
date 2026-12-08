---
type: paper
title: "Fourier Features Let Networks Learn High Frequency Functions in Low Dimensional Domains"
authors: [Matthew Tancik, Pratul P. Srinivasan, Ben Mildenhall, Sara Fridovich-Keil, Nithin Raghavan, Utkarsh Singhal, Ravi Ramamoorthi, Jonathan T. Barron, Ren Ng]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020)"
arxiv: "2006.10739"
summary: Shows that a standard coordinate MLP has a rapidly decaying neural tangent kernel and impractically slow convergence to high frequencies, and that a Fourier feature mapping makes the kernel stationary and tunable so that it can learn them.
review: draft
---

## What it shows

- Uses the neural tangent kernel linear dynamics to say that a component of the training error decays at a rate set by the corresponding kernel eigenvalue, and that a standard MLP's kernel eigenvalues decay rapidly.
- A Fourier feature mapping of the input coordinates makes the composed neural tangent kernel stationary, with a bandwidth set by the scale of the sampled frequencies.
- In one-dimensional regression, a narrower kernel converges for low frequencies but essentially never for high frequencies, while a wider kernel learns all components; the wider kernel can overfit if it is too wide.
- Across image regression, 3D shape regression, computed tomography, MRI reconstruction and inverse rendering, Fourier features improve the results of coordinate MLPs, with random Gaussian features performing best.

## Limits

The analysis is for coordinate MLPs in the neural tangent kernel regime; the task results are experiments. The paper tunes the feature scale on held-out data, and too wide a kernel overfits.