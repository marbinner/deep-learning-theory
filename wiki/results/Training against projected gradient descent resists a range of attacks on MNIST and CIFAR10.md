---
type: result
summary: Training against a projected gradient descent adversary lets a convolutional network on MNIST keep 93.2% accuracy under further such attacks at ε = 0.3, where the standard-trained network falls to 6.4% under fast gradient sign.
rigor: empirical
provenance: published
source: "[[madry2019towards]]"
locator: "Sections 5 and 6, Table 1"
assumes: ["[[Inputs in the unit box]]", "[[Adversarial training]]", "[[Projected gradient descent adversary]]", "[[Cross-entropy loss]]"]
unreported: [target, initialization, regime]
architectures: ["[[Convolutional networks]]"]
about: ["[[Adversarial examples]]"]
review: draft
---

On MNIST, a standard-trained convolutional network of two convolutional layers with 32 and 64 filters and a fully connected layer of 1024 units reaches $99.2\%$ accuracy on natural examples but falls to $6.4\%$ under fast gradient sign perturbations of radius $0.3$. Trained against a projected gradient descent adversary of 40 steps at the same radius, the same architecture keeps $93.2\%$ accuracy under a white-box projected gradient descent attack with 40 steps and no restarts, $91.8\%$ under one with 100 steps and no restarts, $90.4\%$ under one with 40 steps and 20 restarts, $89.3\%$ under one with 100 steps and 20 restarts, $94.0\%$ under a Carlini–Wagner attack with 40 steps, $93.9\%$ under the Carlini–Wagner attack with 40 steps and the stronger variant, and $95.7\%$ under a projected gradient descent attack with 100 steps and 20 restarts from an independently initialized and trained copy of the network (Table 1 of the source). On CIFAR10, the wider of the two ResNets of the source keeps $87.3\%$ accuracy on natural examples and $45.8\%$ under a white-box attack of 20 steps of projected gradient descent at a radius of $8$ on the $0$–$255$ scale, and the source reports that training only against fast gradient sign adversaries leaves the network with no robustness against projected gradient descent at large radii, a failure it attributes to label leaking.

```quote
When training against that adversary, we observe a steady decrease in the training loss of adversarial examples, illustrated in Figure 5. This behavior indicates that we are indeed successfully solving our original optimization problem during training. [...] We evaluate the trained models against a range of adversaries.
```

## Method

The MNIST adversary is projected gradient descent with 40 iterations, step size $0.01$ in the $\ell_\infty$ norm, and the network is the two-convolution-layer architecture above; accuracy is measured on the evaluation set under each attack. The attacks compared in Table 1 are: white-box projected gradient descent with different numbers of iterations and restarts, white-box attacks with the Carlini–Wagner loss, black-box attacks from an independently trained copy of the network, from a version trained only on natural examples, and from a different convolutional architecture. The CIFAR10 network is the $10\times$ wider ResNet of the source, with 5 residual units whose filters number 16, 160, 320 and 640, trained with random crops, flips and per-image standardization; its adversarial examples use a radius of $8$ on the $0$–$255$ scale.

## Remarks

- The robustness is against the attacks in the table, all $\ell_\infty$-bounded or transfer-based; the source says more comprehensive notions of perceptual similarity are future research, and its guarantee is stated for the attacks in its perturbation set: attaining a small adversarial loss gives a guarantee that no allowed attack will fool the network.
- The source does not report the initialization, the optimizer or the learning-rate schedule of the trained networks in the sections quoted, and lists none of them under conditions.
- [[goodfellow2015explaining]] trained on fast gradient sign examples on the same data set a year earlier and reached $17.9\%$ error on such examples; Madry et al. report that at larger radii that training overfits to its own adversary, which is why they train against the iterative attack.
