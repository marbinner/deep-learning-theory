---
type: result
summary: "MLP, ConvNet and ViT-S classifiers trained on partially observed rotated MNIST are much less accurate on the left-out pose of a class than in-distribution, and longer training does not remove the gap."
rigor: empirical
provenance: published
source: "[[perin2024neural]]"
locator: "Section 3 and Figure 1"
assumes: ["[[Partially observed rotated MNIST with a held-out pose]]", "[[Standard supervised training of classifiers on rotated images]]", "[[PyTorch Kaiming-uniform initialization of the rotated-MNIST classifiers]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]", "[[Transformers]]"]
unreported: [regime]
about: ["[[Learning unknown symmetries]]"]
review: draft
---

On [[Partially observed rotated MNIST with a held-out pose|partially observed rotated MNIST]], train three standard networks with an MLP, a ConvNet and a ViT-S architecture on the training split, where one digit class misses its upright pose, and evaluate them on the training split, on the in-distribution test split, and on the out-test split formed by the left-out upright samples of that class ([[Standard supervised training of classifiers on rotated images]], [[PyTorch Kaiming-uniform initialization of the rotated-MNIST classifiers]]). The in-test accuracy tracks the training accuracy, but the out-test accuracy is considerably lower for all three architectures. Training for more than 1000 epochs does not improve out-test accuracy, and the source reports that no grokking happens. Increasing the number of rotation angles in the orbit improves out-test performance across the models, with successful generalization when the number of sampled angles is sufficiently large. The source reads the failure as evidence that conventional architectures do not extrapolate a symmetry observed on other classes and poses to a partially sampled class.

```quote
To illustrate the problem of symmetry learning, we train a range of networks with different architectures (MLP, ConvNet, ViT-S (Dosovitskiy et al., 2021)) on partially observed versions of rotated-MNIST (details of the architectures in App. D).

We start by constructing the rotated-MNIST dataset: for all samples in MNIST, we generate $N$ rotated samples, where the rotation angles are multiples of $2\pi/N$.

[...]

We define the “training” and the “in-test” splits as a 90/10 random split of the whole rotated MNIST dataset, except the upright samples of the leave-out class.
These samples, instead, constitute what we call the ‘‘out-test’’ split.22

[...]

We report the accuracies of the three models in the case of 8 rotation angles in Fig. 1B.
The in-test accuracy closely tracks the training set accuracy; however, the out-test accuracy is considerably lower for all the considered models. Training for very long times ($>$1000 epochs) did not improve out-test accuracy (no grokking happens).

We find that increasing the number of angles leads to better out-test performance across models (Fig. 1C).
Successful generalization is achieved when the number of angles sampled is sufficiently large.
```

> [!notation]
> - $N$ — the number of rotation angles in the orbit of the dataset.

## Method

The source trains each architecture on 8 rotation angles for Figure 1B: an MLP, a ConvNet and a ViT-Simple model, all with the default PyTorch initialization and the Adam optimizer for 20 epochs at learning rate $10^{-3}$ (Appendix D.1). Figure 1 reports accuracy on the training, in-test and out-test splits, with 95% confidence intervals over the ten leave-out classes; Figure 1C varies the number of angles in the orbit. The out-test split is an out-of-distribution task because it consists of the upright pose of the leave-out class, which is absent from training. Each of the three models is measured on the same construction; the source does not report an asymptotic sample-size regime for this experiment, which is why `regime` is listed as unreported.
