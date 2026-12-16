---
type: result
summary: Convolutional relative flatness has positive correlations with the generalization gap across ResNet-18, VGG-16 and DenseNet-121 models trained with SGD with momentum or AdamW, with the correlation much weaker for VGG-16.
rigor: empirical
provenance: published
source: "[[taleghani2026accurate]]"
locator: "Section 5.2, Section 5.3 and Tables 3 and 5"
assumes: ["[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[Trained with SGD with momentum or AdamW across learning rates and batch sizes]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [regime]
quantity: ["[[Convolutional relative flatness]]"]
about: ["[[Flat minima]]"]
review: draft
---

Modified ResNet-18, VGG-16 and DenseNet-121 networks ending in global average pooling are trained on CIFAR-10 with SGD with momentum or AdamW while learning rates and batch sizes vary. The ResNet-18 backbone is pretrained on ImageNet; the source does not specify the initialization of the VGG-16 and DenseNet-121 models. For $84$ modified ResNet-18 models, [[Convolutional relative flatness]] has Pearson correlation $0.5803$, Spearman correlation $0.7621$ and coefficient of determination $0.3367$ with the generalization gap (Table 3). Across modified VGG-16 and DenseNet-121 models the correlations are weaker: Pearson $0.076$, Spearman $0.118$, $R^2 = 0.006$ for VGG-16, and Pearson $0.491$, Spearman $0.443$, $R^2 = 0.242$ for DenseNet-121 (Table 5). SGD with momentum reaches flatter minima and lower generalization gaps than AdamW across the tested learning rates.

```quote
In this subsection, we utilized the convolutional backbone of a pretrained ResNet-18 (He et al. (2016)) on the ImageNet (Deng et al. (2009)). [...]
Then, we trained 84 independent models on Modified ResNet18 and CIFAR-10 (Krizhevsky et al. (2009)).

To ensure the models converged to distinct local minima with varying geometries, we systematically varied: optimizers (SGD and AdamW), and Hyperparameters (Learning rates spanning orders of magnitude and batch sizes) across multiple random seeds. Each point in our analysis represents a fully trained model (30 epochs). For each solution, we computed the generalization gap (18) and our flatness measure ($\kappa(K)$).
```

## Method

The models are modified ResNet-18, VGG-16 and DenseNet-121 backbones whose standard classifier is replaced by a $1 \times 1$ convolutional layer followed by global average pooling and softmax. The ResNet-18 backbone is pretrained on ImageNet (Section 5.2), whereas the source does not report the initialization of the VGG-16 and DenseNet-121 models (Section 5.3). They are trained on CIFAR-10 for $30$ epochs with SGD with momentum or AdamW, varying learning rates, batch sizes and random seeds; the ResNet-18 population has $84$ models. For each trained model the source computes the generalization gap (validation loss minus training loss) and the convolutional relative flatness of Definition 1, and reports regression and rank-correlation statistics for each architecture.

## Remarks

- The exact Hessian-trace formula applies to the final convolutional layer under global average pooling; the paper lists extending the exact trace to internal layers as an open challenge (Section 6.2).
- The correlation varies strongly with architecture, from near zero for VGG-16 to moderate for ResNet-18 and DenseNet-121; the paper reports no causal link between the measure and generalization.
