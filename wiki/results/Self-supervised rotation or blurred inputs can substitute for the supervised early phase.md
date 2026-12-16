---
type: result
summary: "On CIFAR-10, pre-training ResNet-20 by rotation prediction or on 4× blurred inputs gives a state from which iterative magnitude pruning finds trainable subnetworks, though rotation takes about 32 times the supervised epochs."
rigor: empirical
provenance: published
source: "[[frankle2020early]]"
locator: "Section 6 and Figure 9"
assumes: ["[[CIFAR-10]]", "[[Stochastic gradient descent with momentum]]"]
unreported: [initialization, objective]
architectures: ["[[Convolutional networks]]"]
about: ["[[Finding a trainable subnetwork early]]", "[[Early phase of training]]"]
review: draft
---

On [[CIFAR-10]] with ResNet-20, pre-training the network on a self-supervised rotation prediction task for 40 epochs, about 32 times the 1.25 supervised epochs that reach the rewinding point, puts it in a state from which [[Iterative magnitude pruning|iterative magnitude pruning]] finds trainable subnetworks when the pre-trained state is used in place of the original initialization; pre-training for 40 epochs on 4× blurred inputs with their correct labels likewise finds subnetworks similar in performance to those found after 500 supervised iterations. The source uses [[Stochastic gradient descent with momentum|stochastic gradient descent with momentum]] for the runs (Section 6 and Figure 9).

```quote
Indeed, as shown in Figure 9 (upper right), this pre-training regime leads to well-trainable sub-networks, though networks must be trained for many more epochs compared to supervised training (40 compared to 1.25, or a factor of $32\times$). [...] Following Achille et al. (2019), we blur training inputs by downsampling by 4x and then upsampling back to the full size. Figure 9 (bottom left) shows that this pre-training method succeeds: after 40 epochs of pre-training, IMP with rewinding can find sub-networks that are similar in performance to those found after training on the original task for 500 iterations (1.25 epochs). [...] Figure 9 (bottom right) shows that doing so provides the network too little information: no amount of pre-training we considered makes it possible for IMP with rewinding to find sub-networks that perform tangibly better than rewinding to iteration 0. Interestingly however, as shown in Appendix B, trainable sub-networks are found for VGG-13 with this pre-training regime, suggesting that different network architectures have different sensitivities to the deprivation of labels and input content.
```

## Method

The source first trains a randomly initialized, unpruned ResNet-20 on CIFAR-10 with one of four pre-training regimes: random labels (Section 6.1), self-supervised prediction of 90-degree image rotations (Section 6.2), 4× downsampled and upsampled inputs with the correct labels (Section 6.3), or the last two combined. It then treats the state after pre-training as the initialization: it finds masks by iterative magnitude pruning relative to that state and trains the resulting subnetworks from it, reporting the mean and standard deviation over five seeds. The paper uses weight decay and data augmentation but does not name the loss, so `objective` is listed as unreported; it does not state the initialization distribution, so `initialization` is listed as unreported.

## Remarks

- The source reports that pre-training on random labels for up to ten epochs gives no improvement over rewinding to initialization and that longer pre-training begins to hurt accuracy (Section 6.1 and Figure 9).
- It reports that combining blurring and rotation gives too little information for ResNet-20 but still yields trainable subnetworks for VGG-13, so architecture matters (Section 6.3 and Appendix B).
- It reports that pre-training already sparse subnetworks on rotation gives no benefit over rewinding to initialization, and starting from a subnetwork rewound to iteration 500 hurts final accuracy (Section 6.4 and Figure 10).
- The result is empirical: it shows that a label-free or blurred-input objective can reach a similar state on this network and data set, not that the state is identical or that the mechanism is the same.
