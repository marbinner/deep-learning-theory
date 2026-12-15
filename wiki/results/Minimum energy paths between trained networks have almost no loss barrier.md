---
type: result
summary: For CNN, ResNet and DenseNet models on CIFAR-10 and CIFAR-100, the largest training loss on a path between two trained minima is close to the loss at the minima, and the barriers fall as the networks get deeper and wider.
rigor: empirical
provenance: published
source: "[[draxler2018essentially]]"
locator: "Sections 3 and 4, and Table B.1"
about: ["[[Mode connectivity]]"]
uses: ["[[Minimum energy path]]"]
models: []
architectures: ["[[Convolutional networks]]"]
assumes: ["[[CIFAR-10]]", "[[CIFAR-100]]", "[[Cross-entropy loss]]"]
unreported: [initialization, regime]
review: draft
---

Let $\mathcal{L}$ be the training loss. In [[draxler2018essentially]], ten minima are obtained for each architecture from multiple random initializations on CIFAR-10 and CIFAR-100, and for pairs of them a [[minimum energy path]] is approximated with AutoNEB, a chain of intermediate parameter vectors that is relaxed under the component of the loss gradient perpendicular to the path, with the points redistributed along the path in every iteration and the spring force of the band set to zero, which the literature calls the string method (Section 3.1).

The paper reports the following.

- For the basic CNNs, ResNet-8 and ResNets-20 to -56, and DenseNet-40-12 and DenseNet-100-12-BC of the two data sets, the training loss at the highest point of a found path is at most eight times as large as the training loss at the minima (Appendix B, Table B.1: the largest ratio in the table is 8.0, for DenseNet-40-12 on CIFAR-100). Appendix B reports this ratio as hard to interpret directly, since it can approach zero when the network fits the data perfectly, and reports instead that the saddle loss is much closer to the training than to the test loss for all deeper architectures (Appendix B and Figure 5); Figure 5 adds that the training saddle losses are almost identical to the minima on CIFAR-10 on the deep architectures, and that a small gap remains on CIFAR-100.
- On the scale of the loss, the highest loss on the paths of the deep residual and DenseNet architectures is small: for ResNet-32 on CIFAR-10 the average training loss at the minima is 0.0057 and the largest on the paths is 0.0097; for DenseNet-100-12-BC the values are 0.0005 and 0.0026 (Table B.1).
- The test error along the paths increases by at most 0.5 percentage points on CIFAR-10 and 2.2 points on CIFAR-100 for the deep architectures, compared with the minima (Section 4.3).
- The deeper and wider an architecture, the lower are the saddles between its minima, until they essentially vanish for the current-day deep architectures; the paper states this as the trend it observes, and adds that the more complex data set CIFAR-100 raises the barriers (Section 4.3).
- The paths follow smooth trajectories, and they are between 50% and 2.5 times longer than the straight line between the minima (Section 4.4).
- The training loss passes the mean saddle point energy at about 205 (72) epochs, or 78% (52%) of training (Figure 6).

```quote
We connect minima of different CNNs, ResNets (He et al., 2016) and DenseNets (Huang et al., 2017) on the image classification tasks CIFAR10 and CIFAR100 (Krizhevsky & Hinton, 2009) using AutoNEB. [...] Per architecture, we consider ten minima. [...] The minima are constructed from multiple random initialisations and are truly distinct: [...] We report the average cross-entropy loss and misclassification rates over the full training and test data for the minima found. [...] At the same time, the test accuracy is preserved: The classification error only increases slightly by maximally $0.5\%$ ($2.2\%$) for all deep architectures on CIFAR10 (CIFAR100) compared to the minima. [...] We conclude that the saddle points have surprisingly low loss with respect to the metrics above. In other words, there are essentially no loss barriers in current-day deep architectures. [...] The paths are between $50\%$ to $2.5$ times longer than the direct connection between the minima.
```

## Method

AutoNEB runs a small number of nudged-elastic-band iterations at a time and inserts new points where the loss above the linear interpolation between neighbouring points reaches at least 20% of the total energy difference along the path, the deviation being normalised to the range of the losses of the pivots (Section 3.1, Section 4.1 and Appendix A). For each pair of minima the paper runs AutoNEB for a total of 14 cycles of NEB with a decaying learning rate (Section 4.1). The highest point of a computed path is a critical point, which gives an upper bound for the energy at the saddle point of that path and need not be the saddle point between its endpoints (Section 3.1). The true saddle point energy between two minima is bounded from above by the largest loss along a path that connects them (Section 3.2): the source writes the bound in its own symbols, with `L_AB` the largest loss along the path `p_AB` and an asterisk on the letter for the true value. This is how the numbers of this note are to be read. Pairs of minima are ordered by a minimum-spanning-tree procedure that tries to replace the worst local paths with better ones (Section 3.2).

## Remarks

- The source writes the path as `p` and calls the parameter vector of largest loss on a path the saddle point. It uses the words energy and loss interchangeably.
- The numbers of the second and third bullets are read off Table B.1, which lists the average over the paths of the maximum loss of each metric along them and the average at the minima; the largest test-error increase in that table among the deep architectures is 2.2 percentage points (ResNet-32 on CIFAR-100), while the largest over the whole table is 3.3 points on the basic CNN CNN-24 of CIFAR-100. The sentence of Section 4.3 quoted above says that the error increases by at most 0.5 (2.2) points for all deep architectures on CIFAR-10 (CIFAR-100), and Appendix B gives, for the ResNets alone, maxima of 0.7% and 2.9% on CIFAR-10 and CIFAR-100, and for the DenseNets 0.4% and 1.5%.
- The epoch at which the training loss falls below the saddle point energy is reported per architecture in the "epoch" column of Table B.1, which holds 69 to 136 for the basic CNNs and the ResNets on both data sets, 205 for the two DenseNets on CIFAR-10, 166 for DenseNet-40-12 and 205 for DenseNet-100-12-BC on CIFAR-100. The two numbers of the last bullet, 205 and 72, are the epochs at which the training loss passes the *mean* saddle point energy over the deep architectures, in Figure 6; the number 72 is in no row of the table.
- The paths are numerical upper bounds from a heuristic that can stop at a local minimum energy path; the paper does not claim to find the true minimum energy path.
- The experiments are on CIFAR-10 and CIFAR-100 only, and the paper reports no measurement beyond them; its conclusion is drawn for the "current-day deep architectures" it measured, and its authors write that they cannot give a formal characterization of the regime in which the finding holds (Section 5).
- Of the parts of the setup the note records, `data` and `target` are named by [[CIFAR-10]] and [[CIFAR-100]], which are the two image classification tasks of the source; the architecture named in `architectures` is the family of every network of the paper: the basic CNNs of Section 4.2, and the residual and densely connected networks of Sections 4.2 and 4.3. No page of the wiki names those individual networks: [[Convolutional networks]] is the page that carries the convolutional networks of the paper, plain and with a [[Residual connection]] or [[Dense connectivity]].
- The `algorithm` part is left out, and no condition is written for it. The procedure the finding rests on, AutoNEB, is the procedure of the `Method` section above rather than a condition that another paper could share, and the optimizer it relaxes the paths with, SGD with momentum $0.9$ and $l^{2}$-regularisation with $\lambda=0.0001$, is the optimizer of the relaxation rather than the one that found the minima.
- The `regime` part is left out: the source states the widths, depths and numbers of minima it tried, and no size it takes to be large.
