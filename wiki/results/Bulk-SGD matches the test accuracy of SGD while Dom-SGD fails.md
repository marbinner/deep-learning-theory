---
type: result
summary: In a preliminary experiment on full MNIST with an MLP, Bulk-SGD generalizes as well as SGD while Dom-SGD fails to generalize well.
rigor: empirical
provenance: published
source: "[[song2024does]]"
locator: "Appendix H, Figure 45"
assumes: ["[[MNIST]]", "[[Mean squared error]]", "[[Subspace-projected stochastic gradient descent]]"]
unreported: [initialization]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Effective dimension of the training trajectory]]"]
review: draft
---

In a preliminary experiment on the full [[MNIST]] dataset, train a [[multilayer perceptron]] with SGD at learning rate $\eta=0.01$ and switch to [[Subspace-projected stochastic gradient descent|Dom-SGD or Bulk-SGD]] as in the main experiments (Appendix H and Figure 45). With Dom-SGD the training loss does not decrease and the test accuracy does not increase; with Bulk-SGD the training loss decreases and the test accuracy increases similarly to SGD. Thus Bulk-SGD generalizes as well as SGD while Dom-SGD fails to generalize well.

```quote
In this section, we provide preliminary results on test accuracy of SGD, Dom-SGD, and Bulk-SGD. The experiments are conducted on full MNIST dataset with a learning rate $\eta=0.01$ and the plots of train loss and test accuracy are provided in Figure 45. The results show that the trend of test accuracy is similar to that of train loss, i.e., Bulk-SGD generalizes as well as SGD, while Dom-SGD fails to generalize well. [...] In case of Dom-SGD, training loss does not decrease and test accuracy does not increase. In contrast, for Bulk-SGD, training loss decreases and test accuracy increases similar to SGD.
```

## Method

The paper trains an MLP on the full MNIST dataset with SGD and with Dom-SGD and Bulk-SGD at learning rate $\eta=0.01$, and plots training loss and test accuracy against training step in Figure 45 (Appendix H). The text describes the results as preliminary and says that more systematic experiments beyond this preliminary result would help provide deeper insight into the generalization characteristics of Dom-SGD and Bulk-SGD.

## Remarks

- The paper leaves a more systematic study of generalization to future work (Appendix H); this is one dataset and architecture.
- The quote's last two sentences are the caption of Figure 45; the paper does not report test accuracy on the three main datasets of Section 3 in this appendix.
