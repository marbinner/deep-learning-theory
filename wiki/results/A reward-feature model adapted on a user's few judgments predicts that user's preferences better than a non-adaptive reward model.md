---
type: result
summary: On synthetic users over UltraFeedback, a reward-feature model adapted on a new user's few judgments predicts that user's held-out preferences better than a reward model adapted on features learned without distinguishing raters.
rigor: empirical
provenance: published
source: "[[barreto2025capturing]]"
locator: "Section 5"
assumes: ["[[Rater-specific utilities with Bradley-Terry judgments]]", "[[The user of each block draws its own contexts and response pairs independently]]"]
uses: ["[[Reward-feature model]]"]
unreported: [initialization, algorithm, regime]
about: ["[[Learning from inconsistent preferences]]"]
review: draft
---

Under [[Rater-specific utilities with Bradley-Terry judgments]] and under [[The user of each block draws its own contexts and response pairs independently]], on synthetic users built as sign vectors over 13 hand-computed features and scored on UltraFeedback with Gemma 1.1 2B, a [[Reward-feature model]] adapted on a new user's few judgments predicts that user's held-out preferences better than a linear baseline adapted on features learned without distinguishing raters — on 500 held-out users with 10 adaptation examples the accuracy is 0.7053 against 0.6285, with 99% confidence intervals over 5 runs (Table 2 of the source) — and the accuracy on 500 held-out users improves with the number of raters as the bound of [[The empirical loss of a preference classifier on a rater-labeled dataset is close to the population loss]] predicts. The source reads the parity of the non-distinguishing baseline with the non-adaptive one as evidence that "features learned in a user-agnostic way are not capable of capturing the variance of the population".

> [!notation]
> - $u$ — a user of the population: the judge whose preferences are predicted. The source writes the drawn user `H`; this note writes it $u$ because the wiki reserves $H$ for the Hessian.
> - $\hat n$ — the number of a new user's judgments the model is adapted on.

```quote
Note how RFM behaves as predicted by our theoretical results, with performance improving with the number of raters $m$. [...] Also note how RFM can adapt well to a new user using as few as $\hat{n}=30$ examples, and for $d\in\{32,128\}$ performance keeps increasing with $\hat{n}$ (albeit only slightly). This means that, by ranking only $30$ examples, a user can replace a generic reward model reflecting the average opinion of the population $\mathcal{H}$ with a model specialised to them. [...] The linear baseline performs on par with its non-adaptive counterpart, which suggests that features learned in a user-agnostic way are not capable of capturing the variance of the population $\mathcal{H}$.
```

## Method

The source reports this as an experiment, not a theorem, and gives no proof. The users are synthetic: sign vectors over 13 hand-computed features, so the true reward is linear in known features. The reward-feature model is trained on rater-labeled blocks, and adapting to a new user is logistic regression on that user's $\hat n$ judgments with the features frozen. The accuracy is measured on 500 held-out users. The source also reports that in-context adaptation by Gemini 1.5 Pro and GPT-4o with 10 examples reduces to chance.

## Remarks

- The true reward is linear in known features, so this does not show that the method recovers genuinely different objective functions from mixed judgments; the users are constructed, not human.
- The "real user" experiments substitute reward models as users, whose preferences are themselves averages that may have smoothed the heterogeneity away (Section 5 of the source).
- The result is on one dataset and one base model; it is an empirical comparison, not a guarantee, and the source does not report a downstream policy or language-model result.