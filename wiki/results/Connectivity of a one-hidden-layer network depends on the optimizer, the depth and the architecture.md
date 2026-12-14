---
type: result
summary: For a one-hidden-layer ReLU MLP on MNIST, SGD with momentum keeps the error barrier low at every depth; on deeper MLPs the barrier grows with data-set complexity; Adam breaks the connectivity, warmup lowers it, and weight sharing breaks it.
rigor: empirical
provenance: published
source: "[[altintas2023disentangling]]"
locator: "Sections 3 and 4, Tables 1 and 2"
about: ["[[Linear mode connectivity]]"]
uses: ["[[Error barrier]]", "[[Linear mode connectivity (definition)]]", "[[Stochastic gradient descent with momentum]]", "[[Adam]]", "[[Cross-entropy loss]]", "[[CIFAR-10]]", "[[CIFAR-100]]"]
models: ["[[Two-layer network]]", "[[Deep linear network]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]", "[[Transformers]]"]
assumes: ["[[Cross-entropy loss]]", "[[Stochastic gradient descent with momentum]]", "[[Adam]]", "[[MNIST]]", "[[CIFAR-10]]", "[[CIFAR-100]]", "[[Tiny ImageNet]]"]
unreported: [initialization, regime]
review: draft
---

[[altintas2023disentangling]] measure the [[Error barrier|error barrier]] between two runs of SGD that start from the same random initialization and differ only in their sample of SGD noise (data orderings and augmentations), for models trained 200 epochs with the [[Cross-entropy loss|cross-entropy loss]]; the non-linear models reach a training loss near zero, while the linear models of Table 1 reach a train cross entropy of 0.2 to 0.3 and above 90% test accuracy. They report:

- Logistic regression is linearly mode connected for every data set, batch size and optimizer tried: the paper expected it to be connected because it is a convex problem, and confirms this empirically; the barriers in Table 1 of the source are at most 0.12 percentage points.
- With [[Stochastic gradient descent with momentum|SGD with momentum]], linear networks of 2, 4 and 8 layers remain very connected, with test barriers between 0.01 and 0.06 percentage points for batch size 1024.
- [[Adam]] breaks the connectivity that SGD keeps: for the 4-layer linear network the test barrier is 47.74 percentage points at a high learning rate (0.005) and 0.07 at a medium one (0.001); at the high learning rate for the 8-layer linear network, training with SGD with momentum is unstable (marked $\ast$ in Table 1 of the source) while Adam gives a measured barrier of 68.22 percentage points test. The paper attributes the difference to Adam's adaptivity and reports that across all settings considered Adam tends to amplify the barriers.
- For an MLP with one hidden layer and ReLU activation trained with SGD, the barrier stays near zero at a high learning rate (0.05 percentage points test) and falls further with linear warmup for 10 epochs (0.02). For Adam at a high learning rate it is 2.86, and warmup brings it back to 0.23.
- Turning the activation non-linear at larger depth enlarges the barrier even for SGD, while the one-hidden-layer case remains robust.
- Within the one-hidden-layer model, imposing sparsity to obtain a locally connected layer preserves connectivity, while tying the weights of a convolution or using a single attention layer breaks it: the paper suggests that weight sharing might play a more important role for connectivity than previously appreciated.
- With increasing data-set complexity, MNIST, [[CIFAR-10]], [[CIFAR-100]] and [[Tiny ImageNet]], and with the barrier normalized by the mean endpoint test accuracy, the more complex the data set the larger the barrier. This analysis runs on 2-, 4- and 8-layer MLPs trained with SGD with momentum, and the 2-layer runs at the high learning rate have unstable training on CIFAR-10, CIFAR-100 and TinyImageNet (Table 4 of the source).

```quote
Surprisingly, we observe that for SGD with momentum, linear networks remain very connected even up to $8$ layers. ADAM on the other hand quickly breaks connectivity even for shallower networks. [...] Given its strong connectivity values and non-trivial nature, we will adopt the 1 hidden-layer ReLU MLP trained with SGD as our minimal model which still exhibits LMC. [...] We observe that the LC-CNN remains very connected but both the CNN and attention-based model experience a decay in connectivity. These results suggest that weight-sharing might play a more important role for connectivity than previously appreciated. [...] In Figure 3, we observe that task complexity hinders LMC when accounted for the overall performance. The more complex the dataset, the larger the barrier and the difference between the training and test barriers.
```

## Method

Two independent runs of SGD from the same random initialization are trained for 200 epochs; the barrier is computed from the test error at 11 equally spaced values of the mixing parameter, as the maximum error minus the mean endpoint error, and the paper also reports a normalized version divided by the mean endpoint test accuracy. A pair is called linearly mode connected when the barrier is below 2%. The architectural interventions are made inside the one-hidden-layer model: a locally connected layer and a convolution are obtained by sparsity patterns and weight tying on the same weight matrix (Appendix D of the source).

## Remarks

- The result is empirical. The comparisons across depths, optimizers and data sets are measurements on these architectures and these settings, not theorems.
- The one-hidden-layer ReLU MLP trained with SGD is the minimal model at which the paper observes linear mode connectivity robustly, and it adopts it for its interventions.
- Varying the batch size, turning off momentum, adding weight decay or a cosine learning-rate schedule does not change the behaviour in the paper's preliminary experiments (Appendix C of the source).
- The source does not report the barrier for data sets beyond the four listed, so the conditions on the data named in `assumes` name only those tried; no limit or asymptotic regime is studied, so `regime` is unreported.
