---
type: result
summary: In SGD on a wide network, a smaller batch size induces more catapults, and the test loss falls and the alignment with the true predictor's average gradient outer product rises as the number of catapults increases.
rigor: empirical
provenance: published
source: "[[zhu2024catapults]]"
locator: "Section 4"
assumes: ["[[Squared loss]]", "[[Stochastic gradient descent (definition)]]", "[[Batch gradient above the critical learning rate]]"]
uses: ["[[Average gradient outer product (definition)]]", "[[Neural tangent kernel (definition)]]"]
unreported: ["data", "initialization", "target"]
about: ["[[Catapult phase]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
review: draft
---

Train a neural network with the [[Squared loss|squared loss]] by mini-batch [[Stochastic gradient descent (definition)|SGD]] at a learning rate above the critical learning rate of some batches ([[Batch gradient above the critical learning rate]]). The source reports, across three synthetic regression tasks and four real-world datasets, that as the batch size decreases:

- the number of catapults increases, counted as the occurrences of $\eta - \eta_{\mathrm{crit}}(X_{\mathrm{batch}}) > 10^{-8}$ up to the best validation loss or error;
- the test loss or error decreases;
- the alignment with the [[Average gradient outer product (definition)|average gradient outer product]] of the true predictor improves, measured as the cosine similarity between the AGOP of the trained predictor and that of the true model.

The same trend holds in full-batch gradient descent when the learning rate is raised during training to induce multiple catapults: the test loss decreases as the number of catapults increases while the AGOP alignment increases. The correlation between AGOP alignment and test performance also holds across GD, SGD, SGD with momentum, RMSprop, Adagrad, Adadelta and Adam on the same task.

```quote
In Fig. 9, we can see that across all tasks, as the batch size decreases, (1) the number of catapults increases, (2) the test loss/error decreases and (3) the AGOP alignment improves. These findings indicate that in SGD, a smaller batch size leads to more catapults which in turn improves the test performance through alignment with the AGOP. These observations are consistent with our findings in GD.
```

## Remarks

- The source offers this as its explanation of why smaller batches generalize better: smaller batches have higher variance in the eigenvalues of the tangent kernel, so more batches satisfy $\eta > \eta_{\mathrm{crit}}(X_{\mathrm{batch}})$, and each catapult increases the alignment with the true predictor's AGOP.
- The account is a proposal tested by correlation, not a theorem; the source says it "posits" the explanation.
- The AGOP alignment helps when the true predictor's index space is low-rank; on a full-rank task that the [[Neural tangent kernel (definition)|NTK regime]] learns well, catapults do not improve the test performance or the alignment as much (the source's Figure 28 and Remark 5).
- The experiments substitute a state-of-the-art model for the true predictor when it is unavailable; the source uses two-layer and four-layer FCNs and five-layer CNNs, and reports the results as the average of three independent runs.
- At a sufficiently small learning rate no catapult occurs for any batch size, and the source reports that decreasing the batch size then has little effect on generalization (its Figure 10).