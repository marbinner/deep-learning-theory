---
type: definition
kind: object
summary: "A data representation on which one classifier is simultaneously optimal in every training environment, so the classifier does not need to change when the environment changes."
axis: algorithm
source: "[[arjovsky2019invariant]]"
locator: "Definition 3"
review: draft
---

An **invariant predictor** is a data representation $\Phi$ on top of which a single classifier is simultaneously optimal in every environment: for every environment $e$, the composition of the classifier with $\Phi$ minimizes the risk of that environment. The representation therefore carries all the information that the classifier needs, and nothing in it that the classifier has to re-weight when the environment changes: the correlations the classifier relies on are the same in every environment. The source calls such a representation one that *elicits* an invariant predictor.

```quote
We say that a data representation $\Phi:\mathcal{X}\to\mathcal{H}$ elicits an invariant predictor $w\circ\Phi$ across environments $\mathcal{E}$ if there is a classifier $w:\mathcal{H}\to\mathcal{Y}$ simultaneously optimal for all environments, that is, $w\in\argmin_{\bar{w}:\mathcal{H}\to\mathcal{Y}}R^{e}(\bar{w}\circ\Phi)$ for all $e\in\mathcal{E}$.
```

> [!notation]
> - $\Phi$ — the data representation, a map from the input space $\mathcal{X}$ to a representation space of rank $r$; $d$ the dimension of the input space. The wiki reserves $\mathcal{H}$ for the reproducing kernel Hilbert space of a kernel, so this note does not use it.
> - $e$ — the index of an environment.
> - $\mathcal{E}$ — the set of environments of the source: the different conditions under which the same pair of variables was measured.
> - $r$ — the rank of the representation $\Phi$; the degree of the linear general position of the training environments.

## Remarks

- For a loss whose optimal classifier is a conditional expectation — the mean squared error and the cross-entropy — the source shows that a representation elicits an invariant predictor exactly when the conditional expectation of the label given the representation is the same in every environment (Section 3, after Definition 3): the classifier does not change across environments because what it conditions on does not.
- The definition is about the training environments; [[A representation invariant across enough training environments is invariant across all environments]] is the theorem that extends invariance across the training environments to all environments.
- A representation can elicit an invariant predictor that is useless: the empty representation is invariant but of weak predictive power (Section 2 of the source). The source therefore adds the requirement that the representation be useful for prediction as well; the invariant predictor alone is not the goal.
- The invariant predictor of the source is also the causal one: in the example of Section 2 it is the predictor that is "the causal explanation about how the target variable takes values across environments", and the source develops this reading in Section 4.3, "Causation as invariance". The page [[Shortcut learning]] uses it as the remedy for a shortcut: a shortcut is a correlation that varies across environments, and the invariant predictor is the one that discards it.