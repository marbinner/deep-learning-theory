---
type: definition
kind: object
family: loss
summary: "The loss with which a segmentation network is trained: one minus the Dice overlap coefficient between the network's soft per-voxel prediction of the foreground and the binary annotation."
axis: objective
source: "[[milletari2016vnet]]"
locator: "Section 3"
task: classification
proper-scoring-rule:
review: draft
---

A **segmentation** assigns to every voxel of an input volume a class, and the source trains a two-class one: foreground and background. The network outputs, for each of the $N$ voxels of a volume, a prediction $s_j \in (0,1)$ that the voxel is foreground and $1 - s_j$ that it is background, and the annotation is the binary volume $g \in \{0,1\}^N$, with $g_j = 1$ where the voxel is foreground. The source writes the overlap of prediction and annotation as the Dice coefficient $D$, a quantity between $0$ and $1$ that it aims to maximise, and the **Dice loss** is one minus it:

$$D(s, g) = \frac{2\sum_{j=1}^{N} s_j\, g_j}{\sum_{j=1}^{N} s_j^2 + \sum_{j=1}^{N} g_j^2}, \qquad \ell_{\mathrm{Dice}}(s, g) = 1 - D(s, g),$$

which training minimizes over the parameters $\theta$. The source maximises $D$ during training, which is the same objective as minimizing the loss. The source states that the loss needs no re-weighting of samples to establish the balance between foreground and background voxels, in particular when the two are strongly unbalanced, and that it is indicated for binary segmentation tasks; the small foreground region is what motivates the loss: it biases training towards background predictions (Section 3).

```quote
The dice coefficient $D$ between two binary volumes can be written as $$D=\frac{2\sum_{i}^{N}p_{i}g_{i}}{\sum_{i}^{N}p_{i}^{2}+\sum_{i}^{N}g_{i}^{2}}$$ [...] Using this formulation we do not need to assign weights to samples of different classes to establish the right balance between foreground and background voxels, and we obtain results that we experimentally observed are much better than the ones computed through the same network trained optimising a multinomial logistic loss with sample re-weighting (Fig. 6).
```

> [!notation]
> - $D$ — the Dice coefficient of a prediction and an annotation: twice the summed product of their entries over the summed squares of their entries, a number between $0$ and $1$.
> - $s$ — the network's prediction of one volume: $s_j \in (0,1)$ is its estimated probability that voxel $j$ is foreground; $1-s_j$ that it is background. The source writes `p` for it.
> - $g$ — the annotation of a volume: $g_j \in \{0,1\}$, $1$ where voxel $j$ is foreground.
> - $N$ — the number of voxels of a volume; $j$ runs over them.
> - $\ell_{\mathrm{Dice}}$ — the Dice loss on one volume, as a function of $s$ and $g$.

## Remarks

- The source states the loss as the Dice coefficient to maximise, and never writes the one minus; the loss above is the same objective as a loss. The source writes `p` for the network's per-voxel probabilities; this note writes them $s$, because $p$ is the wiki's number of trainable parameters, and keeps $g$ and $N$ of the source, with the index $j$ that the source's gradient formula uses.
- The coefficient is applied to the soft outputs: the source processes the two output volumes of the network through a softmax before the loss layer, so $s_j$ is a probability, not a hard label; the prediction enters the formula through its products and squares with the annotation, $\sum_j s_j g_j$ in the numerator and $\sum_j s_j^2$ in the denominator.
- The family property `proper-scoring-rule` is left empty: the source says nothing about whether the expectation of the loss is smallest at the true distribution, and the loss as stated is a function of one volume and its annotation, not of a predictive distribution over labels.
