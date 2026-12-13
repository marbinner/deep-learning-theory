---
type: definition
kind: procedure
family: regularizer
summary: "A penalty on the disagreement between the output distributions of two dropout sub-models of the same training example, added to the loss beside the negative log-likelihood of both passes."
axis: objective
source: "[[liang2021rdrop]]"
locator: "Section 2.1, Equations (1)-(4)"
built-from: "[[Dropout (definition)]]"
penalizes: "The disagreement between the predictive distributions of two dropout sub-models of the same input: every training step adds the bidirectional Kullback-Leibler divergence between the output distributions of two forward passes that draw independent dropout masks, weighted by a coefficient of its own."
stochastic: yes
review: draft
---

**R-Drop** is a regularizer for training a network with [[Dropout (definition)|dropout]]: each training example $x_i$ is passed through the network twice, the two passes draw independent dropout masks and so are two sub-models of the same network with predictive distributions $\mathcal{P}_1(y_i \mid x_i)$ and $\mathcal{P}_2(y_i \mid x_i)$, and the training objective adds to the negative log-likelihood of the two passes the bidirectional [[Kullback-Leibler divergence]] between those distributions, with a coefficient $\lambda$,

$$\mathcal{L}_i(\theta) = -\log \mathcal{P}_1(y_i \mid x_i) - \log \mathcal{P}_2(y_i \mid x_i) + \frac{\lambda}{2}\Bigl(\operatorname{KL}\bigl(\mathcal{P}_1(y_i \mid x_i) \Vert \mathcal{P}_2(y_i \mid x_i)\bigr) + \operatorname{KL}\bigl(\mathcal{P}_2(y_i \mid x_i) \Vert \mathcal{P}_1(y_i \mid x_i)\bigr)\Bigr).$$

The two passes are run as one forward pass of a doubled mini-batch in which the input is repeated, $[x_i; x_i]$, and the procedure adds no parameter and no change to the architecture. The coefficient is $5$ for translation, $0.7$ for summarization, $1.0$ for language modelling, $0.6$ for image classification, and one of $0.1$, $0.5$ and $1.0$ for the tasks of GLUE (Sections 3.1-3.5), and for the regression task STS-B of GLUE the $L_2$ norm of the difference between the two predictions replaces the divergence, a term the paper calls MSE regularization (Appendix A.4, Eq. (7)).

```quote
Concretely, given the input data $x_{i}$ at each training step, we feed $x_{i}$ to go through the forward pass of the network twice. Therefore, we can obtain two distributions of the model predictions, denoted as $\mathcal{P}^{w}_{1}(y_{i}|x_{i})$ and $\mathcal{P}^{w}_{2}(y_{i}|x_{i})$. [...] Then, at this training step, our R-Drop method tries to regularize on the model predictions by minimizing the bidirectional Kullback-Leibler (KL) divergence between these two output distributions for the same sample, which is:

$$\mathcal{L}_{KL}^{i}=\frac{1}{2}(\mathcal{D}_{KL}(\mathcal{P}^{w}_{1}(y_{i}|x_{i})||\mathcal{P}^{w}_{2}(y_{i}|x_{i}))+\mathcal{D}_{KL}(\mathcal{P}^{w}_{2}(y_{i}|x_{i})||\mathcal{P}^{w}_{1}(y_{i}|x_{i}))).$$ (2)
```

> [!notation]
> - $\mathcal{P}$ — the predictive distribution of the model over the labels, given an input and the parameters $\theta$; $\mathcal{P}_1$ and $\mathcal{P}_2$ are the distributions of the two dropout sub-models of one input.

## Remarks

- The source writes the parameters as `w`, the two distributions as `P^w_1(y_i|x_i)` and `P^w_2(y_i|x_i)`, the divergence as `D_KL`, and the coefficient of the divergence as `α`; this note writes $\theta$, $\mathcal{P}_1$, $\mathcal{P}_2$, $\operatorname{KL}$ and $\lambda$, the wiki's symbol for the strength of a penalty.
- R-Drop adds the divergence as a term of the training objective, so its axis is `objective`, as for [[Label smoothing]]; [[Dropout (definition)]] and [[DropBlock]] change what a training pass computes and add no term to the loss, so they are conditions on the `algorithm`. The coefficient is set per task: the source reports that $1.0$ is a good choice for most GLUE tasks and that the value is sensitive (Appendix A.4 and Table 9), and it studies the effect of the coefficient directly (Section 4.5).
- The source presents R-Drop as a consistency training method and relates it to self-distillation, with the two dropout instantiations of one model as teacher and student (Section 5). It discusses ELD and FD in Section 2.4, which both regularize the hidden states with an $L_2$ distance, argues that the divergence between the output distributions is in the same space as the training objective, and compares R-Drop with FD experimentally in Appendix C.4.
- The source states a bound for a linear model: under the constraint that the mean bidirectional divergence between two dropout sub-models is at most a constant, the difference between the empirical negative log-likelihood of the full model and its expectation over dropout sub-models is at most a constant times the square root of that bound (Proposition 2.1 and Appendix B). It states no such bound for a deep network.
