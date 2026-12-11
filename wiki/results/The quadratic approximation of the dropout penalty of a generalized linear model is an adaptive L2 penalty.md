---
type: result
summary: For generalized linear models, training with dropout noise is the likelihood plus a label-independent penalty; its quadratic approximation is an L2 penalty on the features normalized by the diagonal of an estimate of the Fisher information.
rigor: heuristic
provenance: published
source: "[[wager2013adaptive]]"
locator: "Eq. (5), Eq. (6), Eqs. (9)-(11)"
assumes: ["[[Dropout (definition)]]"]
independent-of: [target, architecture, initialization, regime]
shows: []
uses: ["[[L2 regularization (definition)]]", "[[Generalized linear model (definition)]]"]
models: ["[[Generalized linear model]]"]
review: draft
---

Train a generalized linear model by minimizing the expected noised negative log-likelihood, with each feature vector $x_i$ of the design matrix replaced by $\tilde{x}_i = x_i \odot \xi_i$, where $\xi_i$ has independent entries drawn from $\{0, (1-\delta)^{-1}\}$ with $\mathbb{P}[\xi_{ij} = 0] = \delta$: each feature is set to zero with the dropout probability $\delta$ and rescaled with probability $1-\delta$ (the source's setup, Section 2). Then for a generalized linear model the noised empirical loss, summed over the training examples, is the clean negative log-likelihood plus a penalty that does not depend on the labels (Eq. 4, with $R$ defined by Eq. 5), and a second-order Taylor expansion of the log-partition function $A$ around $x_i \cdot \beta$ gives the quadratic approximation of that penalty

$$\mathrm{Pen}(\beta) = \frac{1}{2}\sum_{i=1}^{n} A''(x_i \cdot \beta)\, \operatorname{Var}_\xi[\tilde{x}_i \cdot \beta]$$

(Eq. 6). For dropout noise the variance is $\frac{1}{2}\frac{\delta}{1-\delta}\sum_{j=1}^{d} x_{ij}^{2}\beta_{j}^{2}$ (Eq. 9), so the quadratic dropout penalty is

$$\mathrm{Pen}(\beta)=\frac{1}{2}\frac{\delta}{1-\delta}\,\beta^{\top}\operatorname{diag}(X^{\top}V(\beta)X)\beta ,$$

(Eq. 11), where $X$ is the design matrix and $V(\beta)$ the diagonal matrix of the second derivatives $A''(x_i \cdot \beta)$. At the maximum likelihood estimate $\beta^{\star}$ given infinite data, $\frac{1}{n}X^{\top}V(\beta^{\star})X$ is an estimate of the Fisher information $\mathcal{I}$, and the paper reads the penalty as an $L_{2}$ penalty applied after normalizing each feature by $\operatorname{diag}(\mathcal{I})^{-1/2}$, the inverse square root of the diagonal (Section 4). The Fisher information is linked to the shape of the level surfaces of the loss around $\beta^{\star}$, and the normalization puts the penalty in a basis where the features have been balanced out; separately, the penalty gives an advantage to confident predictions and small weights, and for logistic regression a weight is not penalized on the examples where its feature is zero (Section 4). For linear regression $V$ is the identity and the dropout objective is a form of ridge regression with each column of the design matrix normalized before applying the $L_{2}$ penalty (Section 4).

```quote
Integrating over the feature noise gives us a noised maximum likelihood parameter estimate [...] For GLMs, the noised empirical loss takes on a simpler form [...] Here, R(β) acts as a regularizer that incorporates the effect of artificial feature noising. In GLMs, the log-partition function A must always be convex, and so R is always positive by Jensen's inequality. [...] Thus, dropout can be seen as an attempt to apply an [...] penalty after normalizing the feature vector by [...]. [...] For linear regression, V is the identity matrix, so the dropout objective is equivalent to a form of ridge regression where each column of the design matrix is normalized before applying the [...] penalty.55 5 Normalizing the columns of the design matrix before performing penalized regression is standard practice, and is implemented by default in software like glmnet for R [16].
```

> [!notation]
> - $\delta$ — the dropout probability: the probability with which a feature is set to zero at training time, as declared in [[wager2013adaptive]]. The wiki's conditions on dropout write the retention probability with the symbol declared in [[Dropout (definition)]].
> - $\beta$ — the coefficient vector of the generalized linear model, the parameters the noised objective is minimized over. The design matrix and its rows $x_i$ are the wiki's $X$ and the training inputs.
> - $\xi$ — the noise of one feature vector: $\xi_i$ has independent entries in $\{0, (1-\delta)^{-1}\}$, zero with probability $\delta$ (the source's noising function of Section 2).
> - $V(\beta)$ — the diagonal matrix with entries $A''(x_i \cdot \beta)$: the second derivative of the log-partition function at the projection of each input.
> - $A$ — the log-partition function of the generalized linear model: the function whose argument $x_i \cdot \beta$ enters the negative log-likelihood.
> - $\mathrm{Pen}(\beta)$ — the quadratic approximation of the noising penalty, the display above; the source writes both the exact penalty of Eq. (5) and its approximation with the same letter and a superscript `q`, and this wiki reserves the bare symbol for the risk.
> - $\mathcal{I}$ — the Fisher information matrix of the negative log-likelihood, $\frac{1}{n}\sum_{i=1}^{n}\nabla^{2}\ell_{x_i,y_i}(\beta^{\star})$.

## Derivation

The source derives it in Sections 2 and 4: integrating the noised likelihood gives the penalty (Eqs. 3–5); the second-order Taylor expansion of $A$ around $x_i \cdot \beta$ with the first-order term vanishing because the noised features have mean $x_i$ gives the quadratic approximation (Eq. 6); Eqs. (9)–(11) compute it for dropout noise. It is a quadratic approximation of an exact identity, not a theorem about the penalty itself: the source verifies it against the exact penalty on logistic regression with Gaussian perturbations, where it tends to overestimate the exact penalty near a prediction of one half and to underestimate it for very confident predictions (Figure 1a), and against the exact dropout penalty during training on a text-classification task, where it is accurate most of the way through and deteriorates slightly as the model becomes confident (Figure 1b, Section 2.1).

## Remarks

- The penalty does not depend on the labels, so noising regularizes the model itself and can be compared with ridge or lasso penalization (Section 2); this is also what lets unlabeled data estimate the penalty (Section 6).
- For logistic regression the quadratic dropout penalty is $\frac{1}{2}\frac{\delta}{1-\delta}\sum_{i,j}p_{i}(1-p_{i})\,x_{ij}^{2}\,\beta_{j}^{2}$ (Eq. 12): a weight earns a large $\beta_{j}^{2}$ if its feature contributes to a confident prediction each time the feature is active, which is why the source expects dropout to beat $L_{2}$ regularization on features that are rare and positively co-adapted with others (Section 4); its footnote is careful that this rewards rare features that are co-adapted, not all rare but discriminative ones. A simulation with 50 rare features active 4% of the time and 1000 nuisance features shows dropout ahead of $L_{2}$ on the instances where the rare features are active (0.73 against 0.66) and ahead on the full test set (0.55 against 0.53), the sampling error on each reported value being within $\pm 0.01$ (Table 3).
- The source's dropout noise is the scaled Bernoulli noise of [[Dropout (definition)]] moved onto the input features, with the scaling $(1-\delta)^{-1}$ so that the noised features have the mean of the clean ones; the identity of Eq. (5) is what makes training on the noised features and predicting on the clean ones formally equivalent (Section 2).
- The result is for generalized linear models; for deep networks with node dropout the analogous expansion is the explicit regularizer of [[Dropout has an explicit penalty effect and an implicit gradient-noise effect]], which is the subject of [[wei2020implicit]].