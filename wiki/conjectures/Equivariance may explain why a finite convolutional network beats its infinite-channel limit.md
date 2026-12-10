---
type: conjecture
summary: Equivariance, and not the topology of the connections, is what the source conjectures contributes to a finite convolutional network trained by stochastic gradient descent beating its infinite-channel Gaussian process.
status: open
provenance: published
source: "[[novak2019bayesian]]"
locator: "Section 5.3, Figure 7"
assumes: ["[[Convolutional network (definition)]]"]
uses: ["[[Neural network Gaussian process (definition)]]"]
independent-of: [data, target, initialization, objective, regime]
architectures: ["[[Convolutional networks]]"]
review: draft
---

On CIFAR-10, a convolutional network trained by stochastic gradient descent with a rectified linear activation and a large learning rate reaches a lower test error than the Gaussian process of its infinite-channel limit, with the same architecture, the same depth and the same weight and bias variances. The same comparison shows no such gap for fully connected networks or for locally connected networks, which have the same local topology and no weight sharing. The source conjectures that equivariance contributes to the difference: the property that the locally connected networks and the infinite-channel limit both lack, with the hyperparameters set correctly.

```quote
We conjecture that equivariance, a property lacking in LCNs and the Bayesian treatment of the infinite channel CNN limit, contributes to the performance of SGD-trained finite channel CNNs with the correct settings of hyperparameters.
```

> [!notation]
> - $\mathrm{LCN}$ — a locally connected network: the same connectivity pattern as a convolutional network, with its own coefficients at every spatial position instead of one shared kernel.

## Evidence

- The gap is measured, and the two controls are measured with it. Table 1 of the source reports, for the best model of each family on CIFAR-10 at 100% training accuracy: the convolutional network with rectified linear activation and a large learning rate at 24.76% test error against its Gaussian process at 32.86%; the convolutional network with a small learning rate at 33.31%, and the fully connected network at 45.52% against the fully connected Gaussian process at 41.06%. Figure 7 shows the same ordering, and the source states that the differences "are not observed between FCNs and FCN-GPs (left), or between LCNs and LCN-GPs".
- The comparison is at matched architecture and matched hyperparameters chosen for the convolutional network, which is the direction that favours the network; the source says the hyperparameters were "chosen for good SGD-trained CNN performance".
- The source reports the counter-evidence itself: it cites Bartunov et al. (2018), who found equivariance not to give a substantial performance gain in a different setting, and it says that disentangling stochastic optimization from finite-width effects needs more work.

## Remarks

- This is a conjecture of the source, stated as one, and the wiki records it as such: no theorem here says that equivariance is the cause. The source's own wording is that equivariance "contributes to the performance" of these networks, not that it is the whole reason for the gap; the caption of Figure 7 goes further and says the differences between convolutional networks and their Gaussian processes, absent for the other two families, suggest that "equivariance is the underlying factor responsible", but the conjecture in the text is the weaker claim this note records. The measurement is of one dataset, one architecture family and one training regime.
- The source's own account of why the infinite-channel limit cannot show the effect is in [[In the wide Bayesian limit without pooling weight sharing changes nothing]]: without pooling the outputs of the limit are not translation equivariant, so the equivariance of the layers is invisible to it.
- The comparison with pooling is missing on the network side: the source says that a large-scale comparison between convolutional networks and Gaussian processes with pooling was not computationally feasible and that only one Gaussian process with pooling was evaluated, leaving their relative performance open.
- The source's symbols are `LCN` for the locally connected network and `CNN-GP` for the Gaussian process of the convolutional network; this wiki keeps `LCN` and writes the process as in the text above.