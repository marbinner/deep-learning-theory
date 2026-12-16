---
type: assumption
summary: "Three non-equivariant molecular models are trained by the standard recipes of their original publications with mean-squared error; EScAIP uses no data augmentation, while Proteína and VoxMol use rotation augmentation."
axis: algorithm
source: "[[shen2025training]]"
locator: "Section 3 and Appendix D.1–D.3"
review: draft
---

Three high-dimensional molecular tasks are trained by the standard training procedure of their original publications: force-field prediction with EScAIP, conditional flow matching with Proteína, and denoising voxelized atomic densities with VoxMol. All three use a mean-squared error loss. EScAIP follows its original recipe without data augmentation; Proteína is trained with data augmentation for rotational equivariance, and VoxMol applies random rotations and translations during training.

```quote
To gain insight into the empirical learning behavior of non-equivariant models, we apply our loss decomposition framework to three high-dimensional learning problems on 3D molecules, each with a distinct task and a modern non-equivariant model architecture.
For each task, we follow the standard training procedure described in its original publication.
The tasks span predictive regression tasks, autoencoding, as well as generative modeling.
Notably, all tasks use a mean-squared error loss, so our framework provides an exact decomposition of $\mathcal{L}(f)$ into $\mathcal{L}_{\text{mean}}$ and $\mathcal{L}_{\text{equiv}}$.
We report both of these metrics, as well as the percentage of the total loss attributable to the model’s lack of equivariance, on a held-out dataset during training.

[...]

We follow the same training recipe as the original repository, which does not use data augmentation.
We suspect that data augmentation is not as important for EScAIP because it operates on rotation-invariant features.

[...]

The learning task is made rotationally equivariant through data augmentation, aligning it with $SO(3)$ acting on atom coordinates in $\mathbb{R}^{3}$.

[...]

During training, data augmentation is performed by applying random rotations and translations to each sample.
```

> [!notation]
> - $G$ — the compact symmetry group under which training points are randomly transformed.
> - $T$ — a group transformation applied during augmentation.

## Remarks

- The source says each task follows the standard training procedure of its original publication and gives the datasets, architectures and hyperparameters in Section 3 and Appendix D; Appendix D.1 states that the EScAIP recipe does not use data augmentation.
- The assumption is used by [[Symmetry-agnostic molecular models learn 3D-rotational equivariance within ten thousand steps]].
