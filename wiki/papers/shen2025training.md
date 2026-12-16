---
type: paper
title: "Training Dynamics of Learning 3D-Rotational Equivariance"
authors: ["Max W. Shen", "Ewa Nowara", "Michael Maser", "Kyunghyun Cho"]
year: 2025
venue: "Transactions on Machine Learning Research (TMLR), accepted"
arxiv: "2512.02303"
summary: "A loss decomposition into twirled-prediction error and equivariance error, and empirical evidence that symmetry-agnostic molecular models learn 3D-rotation equivariance quickly under augmentation."
review: draft
---

## What it shows

- For an invariant data distribution and loss with random data augmentation over a compact group $G$, the total loss decomposes as $\mathcal{L}(f) = \mathcal{L}_{\mathrm{mean}}(f) + \mathcal{L}_{\mathrm{equiv}}(f)$, where $\mathcal{L}_{\mathrm{mean}}$ is the loss of the twirled (group-averaged) prediction and $\mathcal{L}_{\mathrm{equiv}}$ is the variance of twisted predictions. Proposition 1 states the decomposition exactly for mean-squared error; for convex losses with non-negative outputs the paper defines $\mathcal{L}_{\mathrm{equiv}} := \mathcal{L} - \mathcal{L}_{\mathrm{mean}}$, which is non-negative and zero for exactly equivariant models (Section 2.1).
- Empirical study on three molecular tasks with non-equivariant architectures trained with averaged rotation augmentation: force-field prediction with EScAIP (graph transformer), conditional flow matching with Proteína (transformer), and denoising voxelized atomic densities with VoxMol (3D convolutional network). All use mean-squared error loss. The paper reports that the percent validation loss from equivariance error falls rapidly to at most $2\%$ within $10^3$–$10^4$ training steps, robust to model and dataset size (abstract and Section 3).
- For EScAIP, percent validation loss from equivariance error drops to $0.1\%$ within the same range, with exceptions at the smallest training sets of 500 and 5k examples where equivariance error later increases; models trained on larger sets converge to under $0.1\%$. Proteína reaches up to about $6\%$ at flow-matching time $0.90$ after $10^6$ steps, and VoxMol falls from an initial $80\%$ to about $2\%$ within $10^3$–$10^4$ steps (Sections 3.1–3.3).
- The paper attributes the fast drop to $\mathcal{L}_{\mathrm{equiv}}$ having a smoother and better-conditioned loss landscape than $\mathcal{L}_{\mathrm{mean}}$: at early checkpoints the measured condition number is about $1000\times$ smaller for EScAIP, $100\times$ for Proteína and $10\times$ for VoxMol (Section 3.4).
- The paper also proves relationships between relative equivariance error and gradients for analytic networks and losses (Propositions 2 and 3), and a quadratic bound between equivariance error and distance to the equivariant parameter subspace for EScAIP and more general architectures (Theorems 4 and 5; Theorem 6 bounds the gradient norm linearly in the parameter deviation).

## Limits

- The empirical result measures the share of held-out loss attributable to equivariance error during training of symmetry-agnostic models with randomized augmentation; it does not measure sample complexity against an equivariant architecture, nor the number of examples needed to reach a given accuracy. The paper notes that per GPU-hour, non-equivariant models can still achieve lower test loss because of the efficiency gap of equivariant architectures.
- The experimental evidence is for 3D rotations ($SO(3)$ for force fields and flow matching, and 16 axis-preserving 90-degree cube rotations for voxel denoising), with the tested architectures and molecular datasets; the paper says other symmetry groups may be easier or harder to learn (Section 6). The small training-set experiments (500 and 5k examples for EScAIP) are an exception to the long-term decrease of equivariance error.
- Proposition 1 is exact for mean-squared error; the extension to general convex losses is a definition of the non-negative gap rather than an exact variance decomposition.
- The theoretical results in Section 4 relate equivariance error to gradients and parameter deviation; they do not yield a sample-complexity theorem for learning a symmetry from data.

> [!notation]
> - $G$ — the compact group of transformations of the task.
