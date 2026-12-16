---
type: result
summary: "On three molecular tasks, symmetry-agnostic models trained by their standard recipes reduce the equivariance-error share of held-out loss to at most two percent within one to ten thousand steps, robust to model and dataset size."
rigor: empirical
provenance: published
source: "[[shen2025training]]"
locator: "Abstract, Section 2.1, Section 3 and Section 3.4"
assumes: ["[[Rotation-invariant joint distribution with randomized augmentation]]", "[[Rotation-invariant loss and randomized augmentation]]", "[[Standard training of molecular models with data augmentation]]", "[[Mean squared error]]"]
architectures: ["[[Graph neural networks]]", "[[Transformers]]", "[[Convolutional networks]]"]
unreported: [initialization, regime]
about: ["[[Learning unknown symmetries]]"]
review: draft
---

On three high-dimensional molecular tasks with mean-squared error loss, train non-equivariant models by the standard recipe of their original publications ([[Rotation-invariant joint distribution with randomized augmentation]], [[Standard training of molecular models with data augmentation]]): Proteína and VoxMol use rotation augmentation, while EScAIP is trained without data augmentation. The model families are EScAIP for force-field prediction (a graph transformer), Proteína for conditional flow matching (a transformer) and VoxMol for denoising voxelized atomic densities (a 3D convolutional network). Measure the decomposition of the held-out loss into twirled-prediction error and equivariance error ([[The MSE loss of a randomly augmented model splits into twirled-prediction error and equivariance error]]). The source notes that the decomposition may not apply to the training loss of a model trained without augmentation, but remains valid for held-out loss. The share of held-out loss attributable to equivariance error falls to at most $2\%$ within $10^3$–$10^4$ training steps, a result the source reports as robust to model size from 1M to 400M parameters and to dataset size from 500 to 1.1M examples. The source attributes the fast decrease to a smoother and better-conditioned loss landscape for the equivariance error: at early checkpoints its measured condition number is about $1000$ times smaller for EScAIP, $100$ times smaller for Proteína and $10$ times smaller for VoxMol than that of the twirled-prediction error.

```quote
While data augmentation is widely used to train symmetry-agnostic models, it remains unclear how quickly and effectively they learn to respect symmetries.
We investigate this by deriving a principled measure of equivariance error that, for convex losses, calculates the percent of total loss attributable to imperfections in learned symmetry.
We focus our empirical investigation to 3D-rotation equivariance on high-dimensional molecular tasks (flow matching, force field prediction, denoising voxels) and find that models reduce equivariance error quickly to $\leq$2% held-out loss within 1k-10k training steps, a result robust to model and dataset size.
This happens because learning 3D-rotational equivariance is an easier learning task, with a smoother and better-conditioned loss landscape, than the main prediction task.
For 3D rotations, the loss penalty for non-equivariant models is small throughout training, so they may achieve lower test loss than equivariant models per GPU-hour unless the equivariant “efficiency gap” is narrowed.
```

## Method

The source trains EScAIP 6M on a subset of SPICE with 950k training examples for 30 epochs at batch size 64, varying model size (1M, 4M, 6M), training-set size (950k, 50k, 5k, 500) and optimizer or learning rate (Section 3.1). For EScAIP the equivariance-error share falls to $0.1\%$ within $10^3$–$10^4$ steps, robust to training-set size, model size and optimizer, with the exception of training sets of 500 and 5k examples where it later increases; typical models converge below $0.1\%$ (Section 3.1). It trains Proteína at 60M and 400M parameters on the PDB (225k training examples) and on 1% and 0.1% subsets (2k and 200 examples), finding the early dip for all flow-matching times and a maximum equivariance error of about $6\%$ at flow-matching time $0.90$ after 1M steps (Section 3.2). It trains VoxMol at 111M parameters on GEOM-drugs (1.1M examples) and on smaller dataset and model sizes, finding a fall from an initial $80\%$ to about $2\%$ within $10^3$–$10^4$ steps (Section 3.3). For the loss-landscape analysis it computes Hessian condition numbers at 500 steps on a batch for a subset of parameters, finding about $10^9$ against $10^6$ for EScAIP, $2\cdot10^{10}$ against $10^8$ for Proteína, and $5\cdot10^9$ against $6\cdot10^8$ for VoxMol (Section 3.4). The source does not report an asymptotic sample-size regime, and it says other symmetry groups may be easier or harder to learn (Section 6).
