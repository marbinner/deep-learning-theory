---
type: result
summary: In a two-hidden-layer MLP on odd-even MNIST and a Wide ResNet on CIFAR-10, the tangent kernel's alignment with the labels rises during training and stabilizes, while it stays constant under kernel gradient descent with the initial kernel.
rigor: empirical
provenance: published
source: "[[shan2021theory]]"
locator: "Section 3, Figure 1, and Section 4.2, Figure 2"
assumes: ["[[Odd-even MNIST task]]", "[[CIFAR-10]]", "[[Binary classification task]]", "[[Gradient descent (definition)]]", "[[Stochastic gradient descent (definition)]]"]
unreported: [objective, initialization]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
quantity: ["[[Kernel-target alignment]]"]
about: ["[[Kernel alignment during training]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

In the experiments of the source:

- A [[Multilayer perceptron|multilayer perceptron]] with two hidden layers of 500 ReLU units, trained by [[Gradient descent (definition)|full-batch gradient descent]] on a subset of MNIST for the [[Odd-even MNIST task]], has a [[Kernel-target alignment]] that increases during training and then stabilizes, while kernel gradient descent with the initial kernel, at the same or a rescaled learning rate, keeps it constant. The source does not give the size of this subset; its 1000-example MNIST run in Appendix E.2 is a 10-class run.
- A [[Convolutional networks|Wide ResNet]] trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] on 100 images of [[CIFAR-10]] with [[Binary classification task|binary labels]] shows the same rise. Rescaling the output of the network to increase the feature learning rate makes the alignment rise faster and reach a higher final value, and the loss fall faster.

```quote
The alignment between the NTK and the task kernel throughout training increases to an asymptote for the neural network but remains constant for the static kernel dynamics (KGD, aKGD). [...] For $\gamma=1$, the network is sufficiently wide that no significant feature evolution occurs, but at large $\gamma$, the NTK reaches a high final alignment value. Consistent with our OFE toy model, the NNs trained with highest $\gamma$ not only align more quickly but also reach a higher final alignment value.
```

## Method

- **Odd-even MNIST.** A fully connected ReLU network with two hidden layers of width 500, trained on a subset of MNIST for odd-even binary classification (Section 3, Figure 1). The source gives neither the number of examples, the loss nor the learning rate of this run. Appendix E.2 gives 1000 examples and a fixed learning rate of 20 for its MNIST runs, whose targets are 10-hot vectors; those are the 10-class runs, not this one. Alignment is computed from the empirical tangent kernel on the training inputs and compared with the loss of kernel gradient descent with the initial kernel and with that kernel rescaled to the norm of the final one (Figure 1).
- **CIFAR-10.** A Wide ResNet with width factor 3 and block size 2, trained by stochastic gradient descent with a fixed learning rate on 100 CIFAR-10 images from the first two classes, with labels $\pm 1$ (Appendix E.1). The output is rescaled as `g(x) = f(x) / γ` and the learning rate is set to `η_0 γ^2`, so that larger `γ` makes the features move faster relative to the loss. Alignment is measured for `γ = 1` and for larger values (Figure 2).
- The source does not name the loss of either experiment: Appendix E.1 does not name the loss of the Wide ResNet, and Appendix E.2 says only that the loss is averaged over the batch and the classes. The theory of the paper assumes the mean squared error, and the two-layer experiments of Appendix E.4 and E.5 state it.

## Remarks

- The rise is an observation, not a theorem: the source's theory of the two-layer network predicts the direction and the relative rates of the two blocks, and the source says that its derivation rests on assumptions justified by simulations.
- The comparison with kernel gradient descent is the evidence that the rise is a change in the shape of the kernel and not only in its norm: the rescaled kernel gradient descent matches the norm of the final kernel and still does not reproduce the loss of the network (Figure 1A).
- The source reports the same rise in a convolutional network on CIFAR-10 and in a two-layer ReLU network on random binary labels (Figures 2 and 6); this note names the two experiments whose setups the source describes in most detail. The mixture of Gaussians of Figure 7 is used for kernel specialization, not for the total alignment.
