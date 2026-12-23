---
type: phenomenon
summary: "Dense networks contain sparse subnetworks that train to full accuracy from their original initialization."
aliases: [LTH]
home:
  - "[[Feature learning]]"
  - "[[Phenomena]]"
prerequisites: ["[[Overparameterization]]"]
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> A dense, randomly initialized network can contain a sparse subnetwork that trains in isolation, from the dense network's own initialization, to the accuracy of the dense network.

**The lottery ticket hypothesis** is the claim, stated by [[frankle2019lottery]] in 2019, that every dense, randomly initialized feed-forward network contains such a subnetwork. The name comes from the initialization: the subnetwork keeps a small part of the dense network's connections, and their initial values are what make the subnetwork trainable. The source asks why, if a network can be reduced in size, one does not train the smaller architecture instead, and lists what it hopes to do next: improve training performance, design better networks, and improve the theoretical understanding of neural networks ([[frankle2019lottery]], Section 1).

The page states the hypothesis and the procedure that finds candidates below. The evidence is strongest in small vision networks, where the subnetworks are called winning tickets ([[frankle2019lottery]]), and weaker at the scale of ImageNet, where later work needs a later starting point ([[frankle2020linear]]).

## The phenomenon

The observation is not merely that a trained network can be compressed. It is that a sparse subnetwork, with its weights reset to the values they had before any training, can be trained on its own to the accuracy of the dense network, in no more iterations. [[frankle2019lottery|Frankle and Carbin]] called such a subnetwork a winning ticket.

![[Winning ticket]]

The hypothesis that [[frankle2019lottery|every dense network]] contains one is a separate statement.

![[Every dense network contains a winning ticket]]

[[frankle2019lottery|Frankle and Carbin]] found candidates with a procedure that trains the network, prunes the smallest weights, and resets the survivors to their initialization.

![[Iterative magnitude pruning]]

The first experiments used a two-hidden-layer fully connected network for MNIST and three small convolutional networks for CIFAR-10. The tickets the paper singles out were a small fraction of the original weights and trained at least as fast as the dense network; tickets pruned further learned more slowly ([[frankle2019lottery]], Sections 2 and 3).

![[Iterative magnitude pruning finds winning tickets in small vision networks]]

The initialization is not incidental. Keeping the mask but drawing new initial weights removes most of the advantage ([[frankle2019lottery]], Sections 2 and 3).

![[Winning tickets lose their advantage when reinitialized]]

## The smallest model that shows it

The smallest setting in which the effect was reported is LeNet-300-100 on MNIST: two fully connected hidden layers of 300 and 100 units and an output layer of 10, with 266,000 weights in all. The network is trained with Adam, then 20% of the weights in each layer are removed by magnitude, with the output layer pruned at half that rate; the survivors are reset to their values at initialization, and the procedure repeats. At 21.1% of the weights remaining, the winning ticket reaches its minimum validation loss 38% earlier than the dense network; at 13.5% it is more accurate at that point; at 3.6% it is back to the dense network's performance ([[frankle2019lottery]], Section 2). [[Iterative magnitude pruning finds winning tickets in small vision networks|The result]] records these numbers.

This is an experimental setting, not a solvable model. The theoretical results below concern a different question: whether a random network contains a good subnetwork at all, without training it.

## Explanations

Several explanations have been offered.

**The initialization is mostly a sign pattern.** [[zhou2019deconstructing|Zhou et al.]] varied the treatment of the kept weights. They found that preserving the sign of each original initial weight improves reinitialization, and that the reshuffle and signed-constant variants with the original signs train as well as rewinding. Magnitudes matter less than signs in their experiments.

![[Only the signs of the initial weights are needed for a winning ticket]]

**The mask alone can carry accuracy.** If the mask is applied to the untrained random network, the result is already far better than chance. [[zhou2019deconstructing|Zhou et al.]] called such a mask a supermask. [[ramanujan2020whats|Ramanujan et al.]] then searched for masks directly, by optimizing scores on the edges while the weights stayed random, and found subnetworks that match trained networks, including on ImageNet.

![[Masks applied to untrained networks reach above-chance accuracy]]

![[Edge-popup finds untrained subnetworks that match trained networks]]

**A random network contains a good weight-subnetwork.** [[malach2020proving|Malach et al.]] proved that a sufficiently wide random ReLU network of twice the depth contains a weight-subnetwork that approximates any bounded target network uniformly, with no training. This is an existence result about expressive power. It does not say that the subnetwork can be found efficiently: the source shows that finding an optimal weight-subnetwork is computationally hard in the worst case, under certain hardness assumptions.

![[A random network contains a weight-subnetwork that approximates a bounded target network]]

**A narrow network can repeat the training of a wide one.** Another kind of ticket keeps whole units and changes their multipliers. For wide two-layer networks, [[wang2026universal|Wang et al.]] show that a few units with new weights have nearly the same prediction after training, under an assumption on how that prediction depends on the start. An original theorem of this wiki covers networks of every depth: [[With SGD a training run at any width is repeated exactly by a network whose size depends only on the run]]. The kept units are units of the wide network times one number each, and the matrices between hidden layers are new. The theorem is an existence statement. The choice uses the whole run of the wide network, and the bound on the size is below the usual widths only for short runs.

```widget
id: size-of-the-narrow-twin
caption: The number of units of a narrow network that repeats a short training run of a wide one exactly, against the width of the wide one. Both networks have two hidden layers with the ReLU. The kept units are rescaled units of the wide network, and the matrix between the layers is new ([[With SGD a training run at any width is repeated exactly by a network whose size depends only on the run]]).
```

**A ticket is stable to SGD noise.** [[frankle2020linear|Frankle et al.]] found that iterative magnitude pruning finds matching subnetworks at extreme sparsity only when the subnetwork is stable to SGD noise: two runs with different data orders and augmentations end in the same linearly connected minimum. In LeNet on MNIST this stability holds at initialization; in larger networks, including ResNet-20 and VGG-16 on CIFAR-10, it appears early in training. Rewinding the surviving weights to that early step, rather than to initialization, makes the procedure find matching subnetworks for ResNet-50 and Inception-v3 on ImageNet.

![[Iterative magnitude pruning finds matching subnetworks only when they are stable to SGD noise]]

![[Rewinding to early training finds matching subnetworks at ImageNet scale]]

The sign result refines which part of the initialization matters: [[zhou2019deconstructing|Zhou et al.]] find that as long as the sign is kept, reinitialization is not a deal breaker, and suggest the basin of attraction for an LT network is quite large. The mask results show that a mask can be good without training: [[zhou2019deconstructing|Zhou et al.]] find Supermasks, and [[ramanujan2020whats|Ramanujan et al.]] find untrained subnetworks that match trained networks. The stability result of [[frankle2020linear|Frankle et al.]] identifies a property that separates the subnetworks that train from those that do not: at extreme sparsity the subnetworks are matching only when they are stable to SGD noise. A supermask is good without training ([[zhou2019deconstructing]]; [[ramanujan2020whats]]); a winning ticket loses its advantage when its initialization is replaced ([[frankle2019lottery]]).

## How robust is it?

The evidence is uneven across settings.

- **Small vision networks.** The original experiments cover MNIST and CIFAR-10, with fully connected and small convolutional networks. The authors say they do not investigate ImageNet, because iterative pruning is computationally intensive, requiring training a network 15 or more times consecutively for multiple trials ([[frankle2019lottery]], Section 6).
- **Deeper networks.** VGG-19 and ResNet-18 on CIFAR-10 do not yield winning tickets at the original higher learning rate. For VGG-19 the lower learning rate brings the subnetworks within 1 percentage point of the dense network without matching it, and warmup finds winning tickets even at the original learning rate; for ResNet-18 no warmup reaches the original learning rate of 0.1 ([[frankle2019lottery]], Section 4).
- **Larger networks at initialization.** Standard ResNet-20 and VGG-16 on CIFAR-10, and ResNet-50 and Inception-v3 on ImageNet, do not yield matching subnetworks at nontrivial sparsity when the surviving weights are rewound to initialization. They do when rewound to an early training step ([[frankle2020linear]], Sections 4.3 and 4.4).
- **What the mask alone gives.** At moderate sparsity, a randomly reinitialized winning ticket can still remain steady or improve in accuracy in Conv-2 and Conv-4, so the structure alone may help. At a smaller $P_\mu$ — a smaller fraction of the weights kept — the initialization is needed. For the convolutional networks, randomly reinitialized tickets are not significantly better than random sparse networks of the same size ([[frankle2019lottery]], Appendix E).
- **Rigorous sanity checks.** [[ma2021sanity|Ma et al.]] revised the definition to add conditions the original does not state — that the dense network be well trained, and that the ticket beat a random reinitialization and an equivalently sized small-dense network by a clear margin — and found that under it their search methods find no ticket on ResNet-20, ResNet-32, ResNet-18, VGG-16 and MobileNet-v1 for CIFAR-10 and CIFAR-100, and on ResNet-18 and ResNet-50 for Tiny-ImageNet and ImageNet-1K: the tickets that beat a reinitialization match a dense network trained at a small learning rate or for too few epochs, and the tickets that match a well-trained dense network do not beat the reinitialization ([[ma2021sanity]], Sections 2.1, 2.2 and 3.1). The authors' negative finding is about the tickets their search methods find under a stricter definition; they say they believe a ticket is likely to exist in a network of an appropriate size trained with a desirable learning rate, and no network here is shown not to contain one.
- **What the theory covers.** The proved result on random networks is about a bounded target network, and it is an existence statement. It does not cover training, and the source shows that finding an optimal weight-subnetwork is computationally hard in the worst case ([[malach2020proving]], Section 2.1).
- **Pre-trained transformers.** [[chen2020lottery|Chen et al.]] extended the lottery ticket observations to a transformer: BERT-base contains subnetworks at 40% to 90% sparsity on GLUE and SQuAD tasks that train in isolation to within one standard deviation of the full model, from the pre-trained initialization itself, and the subnetwork found on the pre-training task is universal in the sense that its transfer performance matches same-task performance in all cases. The conjecture's initialization is random rather than pre-trained, so this setting lies outside it; Chen et al. write that "the main lottery ticket observations remain relevant in this context" ([[chen2020lottery]], Abstract; Sections 4 and 5).

![[Sanity checks find no rigorous winning tickets on standard vision networks]]

![[Pre-trained BERT contains winning tickets found at its initialization]]

## Relation to other ideas

The dense network in the hypothesis is an example of [[Overparameterization]]; the source notes that in practice neural networks tend to be dramatically overparameterized and that contemporary experience and its Figure 1 suggest that overparameterized networks are easier to train ([[frankle2019lottery]], Section 7). The winning ticket is a sparse subnetwork of that model, with the dense model's initialization, rather than a separately initialized smaller network. The stability used to extend the observations to larger networks is linear mode connectivity between the minima of two runs with different SGD noise: two networks are linearly mode connected when the error barrier height along the linear path between them is approximately zero ([[frankle2020linear]], Section 2), as [[Linear mode connectivity (definition)]] says.

## What is not understood

The hypothesis itself is open in general.

![[Every dense network contains a winning ticket]]

[[frankle2019lottery|The source]] also conjectures that stochastic gradient descent seeks out a well-initialized subnetwork; this is not proved or shown empirically in the paper.

![[SGD seeks out a well-initialized subnetwork]]

Later work has measured the conjecture's mechanism without settling it. On MNIST and ImageNet, the initialization of a lottery ticket is close to the pruning solution the ticket is derived from, and the trained ticket stays in that solution's basin ([[evci2022gradient]], Section 4.3).

![[Lottery tickets retrain to the region of the pruning solution]]

The mechanism needs the pruning procedure itself: at a large batch size, where the training of the dense network is stable, iterative magnitude pruning finds tickets that beat a random reinitialization of the kept weights, while at small batch sizes it does not ([[maene2022towards]], Section 2).

![[Winning tickets are found from initialization when the batch size is large]]

And a loss that repels each pruning round's optimum from the previous rounds removes the tickets the procedure finds, with no effect on the reinitialization experiment ([[maene2022towards]], Section 3).

![[A repellent loss removes the lottery tickets that iterative magnitude pruning finds]]

Each paper reads its own measurements without settling the conjecture: a ticket re-learns the pruning solution rather than improving gradient flow ([[evci2022gradient]], Section 1), and existing lottery tickets could not have been found without the preceding dense training by iterative magnitude pruning ([[maene2022towards]], Abstract).

Several specific questions remain.

- **Why does a particular initialization work?** The sign experiments show that the sign pattern is enough in small networks; the source of the sign experiments suggests that the basin of attraction for an LT network is quite large, so an optimizer works anywhere in the correct sign quadrant but has difficulty crossing the barrier between signs ([[zhou2019deconstructing]], Section 5).
- **Why is warmup needed in deeper networks?** The original source plans to explore why warmup is necessary to find winning tickets in VGG-19 and ResNet-18, and leaves it for future work ([[frankle2019lottery]], Section 6).
- **How can a ticket be found without training the dense network many times?** Iterative pruning retrains the network many times. The source calls this costly and lists more efficient search as future work ([[frankle2019lottery]], Section 6). The theoretical result on random networks shows that good subnetworks exist, but also that finding an optimal one is computationally hard in the worst case ([[malach2020proving]], Section 2.1).
- **How far does the phenomenon extend?** The experiments are image classification. The original source does not investigate ImageNet, and later work extends the observations there only by rewinding to early training, not by training from initialization ([[frankle2020linear]], Sections 4.3 and 5).
