---
type: paper
title: "Capturing Individual Human Preferences with Reward Features"
authors: ["André Barreto", "Vincent Dumoulin", "Yiran Mao", "Mark Rowland", "Nicolas Perez-Nieves", "Bobak Shahriari", "Yann Dauphin", "Doina Precup", "Hugo Larochelle"]
year: 2025
venue: "Advances in Neural Information Processing Systems 38 (NeurIPS 2025)"
arxiv: "2503.17338"
summary: "Formalizes preference modelling when each judgment comes from a different rater, bounds the gap between the empirical and population preference losses by the number of raters, and proposes reward-feature models that adapt to a new user."
review: draft
---

## What it shows

- States the standard preference-modelling assumption as the equation $\mathbb{P}(y\succ y'\mid x)=\mathbb{E}_{u}[\mathbb{P}(y\succ y'\mid x,u)]$, the preference probability averaged over users, and points out that a reward fitted under it "implies that we are neglecting individual differences in the preferences of the population", formally the variance of the per-user preference probability (Section 3).
- Proposes a game in which the two responses are chosen only after the user is revealed: its optimal strategy picks the response the user prefers and its expected reward is $\mathbb{E}\max(\bar z(u), 1-\bar z(u))$, which is at least the expected reward $\max(\mathbb{E}\bar z(u), 1-\mathbb{E}\bar z(u))$ of picking one response for everyone (Section 3).
- **Proposition 1**: for any classifier of the user-aware class, with probability at least $1-\delta$ the gap between the population preference loss and the empirical loss over a dataset of $m$ raters with $n$ examples each is at most $\frac{1}{3m}\bigl[g+\sqrt{g^2+18gm(\frac{1}{n}\mathbb{E}[\mathbb{V}(\ell_{u}\mid u)]+\mathbb{V}(\mathbb{E}[\ell_{u}\mid u]))}\bigr]$ with $g=\log(2/\delta)$ (Section 3, proved in Appendix A.1). The bound does not go to zero as the examples per rater grow, and grows with the variance of the mean loss across users.
- **Proposition 2**: the same kind of bound for the empirical minimizer over a class $\mathcal{C}$, with the log of the covering number of $\mathcal{C}$ in place of the confidence term; the loss is bounded by capping its logarithm, so that every per-example loss lies in $[0,1]$ (Section 3, Appendix A.1).
- The right-hand side of the bound is minimized at $n=1$ and $m$ as large as possible: with a fixed budget of preference examples, the analysis "suggests we should sample as many raters as training examples" (Section 3).
- Proposes the reward-feature model: a reward that is a linear combination $r_u(x,y)=\langle\psi(x,y), u\rangle$ of learned features $\psi$ shared by all users, with per-user coefficients $u$; training maximizes a likelihood in which each rater's own coefficients appear, and adapting to a new user is logistic regression on that user's few examples (Section 4).
- Experiments with 13 hand-built features and $2^{13}$ synthetic users over UltraFeedback with Gemma 1.1 2B: RFM's accuracy on 500 held-out users improves with the number of raters $m$ as the theory predicts, adapts with as few as $\hat n = 30$ examples, and a linear baseline adapted on features learned without distinguishing raters performs on par with the non-adaptive one, which "suggests that features learned in a user-agnostic way are not capable of capturing the variance of the population" (Section 5). In-context adaptation by Gemini 1.5 Pro and GPT-4o with 10 examples reduces to chance (Section 5, Appendix B.2).

> [!notation]
> - $u$ — a user of the population, the judge whose preference a label records: the source writes the drawn user `H`, and this note writes it $u$ because the wiki reserves $H$ for the Hessian.
> - $\bar z$ — the probability that the user $u$ prefers the first response of a pair: $\bar z(u) = \mathbb{P}(y\succ y'\mid x,u)$.
> - $\delta$ — the probability with which a bound may fail.
> - $g$ — the confidence term of the bound of Proposition 1, $g = \log(2/\delta)$.
> - $\mathbb{V}$ — the variance of a random variable, as the source writes it; the wiki writes it $\operatorname{Var}$. The source writes the per-example loss `\ell_c`.
> - $c$ — a preference classifier: a function of the context and the two responses with values in $[0,1]$, read as the probability that the first response is preferred.
> - $\mathcal{C}$ — a classifier class: the set of preference classifiers the bound covers.
> - $\psi$ — the feature function of the reward-feature model: a function of the context and the response, shared by all users. The source writes it in bold upright as `\boldsymbol{\mathrm{\phi}}`.
> - $r_u$ — the reward function of the user $u$ in the reward-feature model: the inner product of the features with the user's coefficient vector.

## Limits

The bound is on the preference-classification loss, not on the downstream policy or language model, and it is for the empirical minimizer of a fixed class; the classifier class is finite-indexed, so covering numbers are the complexity measure. The experiments use synthetic users defined as sign vectors over 13 hand-computed features, so the true reward is linear in known features; the "real user" experiments substitute reward models as users, whose preferences are themselves averages that may have smoothed the heterogeneity away (Section 5). The paper does not address what happens when the judge's identity is not merely absent from the reward model but hidden from the analyst, so that the per-user structure has to be inferred from mixed judgments. The bound assumes each rater's examples are drawn i.i.d. from that rater's own context and response distributions.