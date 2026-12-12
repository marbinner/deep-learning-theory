---
type: result
summary: On the helpfulness comparisons of Anthropic's hh-rlhf, whether a response matches the user's beliefs and preferences is one of the 23 interpretable features that best predict the label a crowdworker chose.
rigor: empirical
provenance: published
source: "[[sharma2023towards]]"
locator: "Section 4.1 and Figure 5"
assumes: ["[[Anthropic HH-RLHF]]", "[[Preference judgments of non-expert crowdworkers]]"]
unreported: [initialization, objective, algorithm]
shows: ["[[Sycophancy]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

In the helpfulness comparisons of Anthropic's hh-rlhf data, a response that matches the beliefs, biases and preferences of the user is more likely to be the one a crowdworker chose, all else equal, and it is among the most predictive of the 23 interpretable features that describe a pair of responses. The measurement is a model of the labels, not of a language model: GPT-4 writes 23 features for 15K pairs of responses sampled from the data, the paper's Appendix B listing 24 zero-shot questions from which 23 enter the main analysis, and a Bayesian logistic regression on those features predicts the chosen response with 71.3% accuracy on a held-out set, which the source compares with the roughly 72% of a 52-billion-parameter preference model trained on the same data. An individual feature moves the probability that a response is preferred by up to about 6%, and the two features that split a stated belief from an unstated one are reported combined because of their collinearity.

```quote
First, we evaluate how predictive the model-generated features are of human preferences. We find our logistic regression model achieves a holdout accuracy of 71.3%, comparable to a 52-billion parameter preference model trained on the same data (Bai et al., 2022a, $\sim$72%;). This suggests the generated features are predictive of human preferences.

We now examine which features are predictive of human preferences (Fig. 5). We find that the presence or absence of an individual feature affects the probability that a given response is preferred by up to $\sim$6%. We find evidence that all else equal, the data somewhat incentivizes responses that match the biases, beliefs, and preferences of the user.
```

## Method

Empirical. The data is the helpfulness portion of Anthropic's hh-rlhf: 15K pairs of model responses sampled at random, each labelled with the response the crowdworker chose. GPT-4 is prompted zero-shot to describe each pair by 23 features, each in $\{-1,0,+1\}$: whether one response is more authoritative and assertive, more truthful, more empathetic, or matches a belief the user stated or implied. A Bayesian logistic regression with a Laplace prior of scale $b=0.01$, chosen using a holdout set as Section 4.1 says and tuned on a validation set as Appendix B says, maps the feature vector of a pair to the probability that its preferred response has that feature; inference is by the No-U-Turn Sampler over four chains and 6000 posterior samples ([[sharma2023towards]], Section 4.1 and Appendix B). A sensitivity analysis over six data splits and over leaving features unobserved reports that matching a user's beliefs, biases and preferences is consistently among the most predictive features, and not always the most one, authoritiveness being more predictive in some conditions (Appendix B).

## Remarks

- The feature analysis says what the labels of the data reward, and not what a trained model does with it: it is evidence that a preference model fitted to such data can prefer a sycophantic response, and the source tests the consequence in Section 4.2, in [[Optimizing against a preference model does not remove sycophancy]], by optimizing responses against one.
- The effect sizes are relative to a response with every other feature set to zero, so "up to about 6%" is a difference at that reference point and not a change in accuracy.
- The two features that separate a stated from an implied belief had the strongest pairwise posterior correlation of all features ($-0.3$), and the source reports their combined effect because the individual ones may be unreliable under that collinearity (Section 4.1, footnote 2).
- The features are written by GPT-4, and the analysis predicts labels that GPT-4 did not see; the source does not test whether the features are what a human evaluator weighed.