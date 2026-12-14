---
type: result
summary: On CIFAR-100 with a WideResNet-34-5, backward feature correction happens for at least eight layers, and the lower layers' weights change little.
rigor: empirical
provenance: published
source: "[[allen2020backward]]"
locator: "Section 3.1; Section 8.5, Figures 10 and 11"
assumes: ["[[CIFAR-100]]", "[[Stochastic gradient descent with momentum]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [objective]
shows: ["[[Backward feature correction]]"]
about: ["[[Hierarchical learning and backward feature correction]]", "[[Role of depth in feature learning]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

On [[CIFAR-100]], a WideResNet-34-5 is trained at each depth in four ways: only the first blocks are trained; those blocks are frozen and the rest are trained; a few blocks below that depth are frozen and the rest are trained; and all layers are trained from random initialization, with the first blocks regularized towards the values of the first procedure. The paper reports that backward feature correction *happens* for at least eight layers: if the first $\le k$ blocks are trained for a large $k$ (say $k=21$), the features of the layers $k-8, k-7, \dots, k$ still need to be improved, locally, in order to become the best features compared with training all the layers together. The changes are local: the correlation between the layer weights before and after the correction is more than 0.9, although the lower layers do need to change to obtain the highest accuracy.

```quote
In practice, we demonstrate that backward feature correction may indeed need to be deep. For the 34-layer WideResNet architecture on CIFAR tasks, see Figure 10 on Page 10, we show that backward feature correction happens for at least $8$ layers , meaning that if we first train all the $\leq\ell$ layers for some large $\ell$ (say $\ell=21$), the features in layer $\ell-8,\ell-7,\cdots,\ell$ still need to be (locally) improved in order to become the best features comparing to training all the layers together. [...] We detect that these changes are local: meaning although the lower layers need to change when training with higher layers together to obtain the highest accuracy, they do not change by much (the correlation of layer weights before and after backward correction is more than 0.9).
```

## Method

The architecture is the vanilla WideResNet-34-5 of the source: 34 layers with a widening factor of 5, without the extra widening of the first layer and without the additional linear layer used in the layerwise-training experiments of Section 8.4. For each $k \in \{0, 1, \dots, 10\}$ the source runs four procedures: train only the first $k$ blocks, zeroing all deeper blocks; fix those $2k+1$ convolutional layers and train the deeper blocks from random initialization; fix the blocks up to $k-q$ for $q \in \{1,2,3,4\}$ and train the rest; and train all layers from random initialization while regularizing the weights of the first $k$ blocks to stay close to those of the first procedure. The accuracy of the last against the third, for each $q$, measures how deep backward feature correction must reach. Training uses stochastic gradient descent with momentum 0.9 and a batch size of 125, and the standard data augmentation (random crops, random flips and normalization). Two regularizer weights, 0.0005 and 0.0007, are tried for the last procedure and the better one is reported. For the clean training this statement reports, the source uses an initial learning rate of 0.1, weight decay 0.0005, 120 epochs, and multiplies the learning rate by 0.1 at epochs 80 and 100; the paper's adversarial runs in the same section use a different schedule, which this statement does not report.

> [!notation]
> - $q$ — the number of blocks below $k$ whose weights are frozen while the rest are trained, $q \in \{1,2,3,4\}$.

## Remarks

- The statement is an observation on one architecture and one dataset, not a theorem about depth in general. The paper reports the same kind of measurement on CIFAR-10 and on adversarial training in Figure 14.
- The experiment compares trained networks; it does not measure the distance between features and a target network's features, which is what [[Backward feature correction brings lower-layer features close to the target network's|the theoretical statement]] bounds. Layer-weight correlation is the proxy the paper uses.
- The loss is not named in Section 8.5, and the initialization is reported only as random, so the setup leaves out the objective and the initialization scheme.
- The source writes the number of blocks as `ℓ`; this note writes $k$, a count whose range the text gives.
