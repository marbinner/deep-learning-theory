---
type: assumption
summary: "The image classifiers are trained in the standard supervised classification paradigm, for twenty epochs with the Adam optimizer."
axis: [objective, algorithm]
source: "[[perin2024neural]]"
locator: "Section 1 and Appendix D.1"
review: draft
---

The task is supervised classification of labelled images, and the networks are trained in the standard supervised way for 20 epochs with the Adam optimizer, learning rate $10^{-3}$ and decay rates $(0.7,0.9)$, with the default PyTorch initialization. The source gives further implementation details in its code and Appendix D.1.

```quote
We focus on a supervised classification paradigm where the symmetries of the data are only partially observed during training : for some classes, all possible transformations of a cyclic group are observed during training, while for other classes only a subset of transformations is observed. This scenario replicates realistic real-world learning problems. For example, a child during their development sees a few objects in all possible 3D poses (e.g., the toys they can manipulate), and many objects in only some poses (e.g., heavy furniture). Should we expect a deep network trained on such a data diet to generalize to the partially sampled classes (e.g., recognize a piece of furniture seen from an unusual viewpoint at test time)? In this work, we study the conditions under which deep networks correctly extrapolate the symmetry invariance to the partially sampled classes.

[...]

The models were trained for 20 epochs using the Adam optimizer, using a learning rate of 1e-3 and $(\beta_{1},\beta_{2})=(0.7,0.9).$
```

## Remarks

- The source calls this a standard supervised classification paradigm; Appendix D.1 states the optimizer and schedules, and Section 4.5 reports cross-entropy training for a finite-width MLP. The source does not name the loss of every architecture of Figure 1 in the main text.
