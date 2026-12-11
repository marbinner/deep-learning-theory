---
type: definition
kind: procedure
family: rl-algorithm
aliases: [GSPO]
variant-of: "[[Group relative policy optimization]]"
summary: "A policy-gradient algorithm for language models that clips the length-normalized likelihood ratio of a whole response and uses the standardized rewards of a group as advantages."
axis: algorithm
source: "[[zheng2025group]]"
locator: "Section 4.1, Eq. (5) to (7)"
approach: policy-gradient
on-policy: true
value-function: false
world-model: false
trust-region: clipping
baseline: group-mean
action-space: discrete
review: draft
---

**Group sequence policy optimization** (GSPO) is a policy-gradient algorithm that trains a language model on a reward given to each whole response. The model is a policy $\mathbb{P}_\theta(y \mid x)$ that assigns a probability to a response $y$ given a query $x$. For each query a group of $G$ responses $y_1, \dots, y_G$ is sampled from the old policy $\mathbb{P}_{\theta_{\text{old}}}$ that generated the rollout batch, and a reward $r(x, y_i)$ scores each of them. The advantage of a response is its reward standardized within the group,

$$\hat A_i = \frac{r(x, y_i) - \operatorname{mean}\{r(x, y_i)\}_{i=1}^{G}}{\operatorname{std}\{r(x, y_i)\}_{i=1}^{G}},$$

and the response enters the objective through a sequence-level importance ratio: the ratio of the likelihoods of the whole response under the current and the old policy, raised to the inverse of the number of its tokens,

$$s_i(\theta) = \left(\frac{\mathbb{P}_\theta(y_i \mid x)}{\mathbb{P}_{\theta_{\text{old}}}(y_i \mid x)}\right)^{1/T_i} = \exp\left(\frac{1}{T_i}\sum_{k=1}^{T_i} \log \frac{\mathbb{P}_\theta(y_{i,k} \mid x, y_{i,<k})}{\mathbb{P}_{\theta_{\text{old}}}(y_{i,k} \mid x, y_{i,<k})}\right),$$

which is the geometric mean over the tokens of the response of their likelihood ratios. The objective averages over queries and over the responses of each group and clips the ratio of a response as a whole,

$$\mathcal{J}_{\text{GSPO}}(\theta) = \mathbb{E}_{x \sim \mathcal{D},\, \{y_i\}_{i=1}^{G} \sim \mathbb{P}_{\theta_{\text{old}}}(\cdot \mid x)} \left[ \frac{1}{G} \sum_{i=1}^{G} \min\left( s_i(\theta) \hat A_i, \, \operatorname{clip}\left(s_i(\theta), 1 - \varepsilon, 1 + \varepsilon\right) \hat A_i \right) \right],$$

and the parameters are moved to increase it. Because the ratio and the clipping are those of the whole response, a response that is too far from the old policy is excluded from the gradient as a whole; in [[Group relative policy optimization]] the ratio and the clipping are those of each token, while the group-standardized advantage is the same in the two algorithms.

> [!notation]
> - $G$ — the group size: the number of responses sampled to one query.
> - $r(x, y)$ — the reward of the response $y$ to the query $x$.
> - $\hat A_i$ — the advantage of the response $y_i$: its reward standardized within the group.
> - $s_i(\theta)$ — the sequence-level importance ratio of the response $y_i$.
> - $\theta_{\text{old}}$ — the parameters of the policy that generated the responses, held fixed during the update.
> - $T_i$ — the number of tokens in the response $y_i$; $y_{i,k}$ is its $k$-th token.
> - $\varepsilon$ — the clipping range of the importance ratio.
> - $\mathcal{J}_{\text{GSPO}}$ — the objective that GSPO maximizes.
> - $\operatorname{mean}$ — the mean of the rewards of the group.
> - $\operatorname{std}$ — the standard deviation of the rewards of the group.
> - $\operatorname{clip}$ — the clipping operator: it leaves a number in the interval from $1 - \varepsilon$ to $1 + \varepsilon$ unchanged and moves one outside to the nearer end of the interval.

```quote
While the token-level importance weight $\frac{\pi_{\theta}(y_{i,t}|x,y_{i,<t})}{\pi_{\theta_{\text{old}}}(y_{i,t}|x,y_{i,<t})}$ is problematic in GRPO, we observe that in the context of language generation, the sequence-level importance weight $\frac{\pi_{\theta}(y|x)}{\pi_{\theta_{\text{old}}}(y|x)}$ has a clear theoretical meaning: it reflects how far the response $y$ sampled from $\pi_{\theta_{\text{old}}}(\cdot|x)$ deviates from $\pi_{\theta}(\cdot|x)$, which naturally aligns with the sequence-level reward and can also serve as a meaningful indicator of the clipping mechanism. [...] we propose the Group Sequence Policy Optimization (GSPO) algorithm. GSPO employs the following sequence-level optimization objective: [...] where we adopt the group-based advantage estimation: [...] and define the importance ratio $s_{i}(\theta)$ based on sequence likelihood (Zheng et al., 2023): [...] Therefore, GSPO applies clipping to entire responses instead of individual tokens to exclude the overly “off-policy” samples from gradient estimation, which matches both the sequence-level rewarding and optimization.
```

## Remarks

- The source writes the query as `x`, the response as `y`, the policy as `π`, its parameters as `θ` and `θ_old`, the number of tokens of a response as `|y_i|`, and the token index as `t`. This note keeps $x$ for the query and $y$ for the response, the sequence the model predicts token by token, and writes the number of tokens as $T_i$ and the token index as $k$, because $\pi$ is the wiki's circle constant and $t$ is training time.
- The source scores a query-response pair with a verifier, a reward $r(x,y) \in [0,1]$, and does not say how the verifier is built.
- The ratio in the objective is raised to the inverse of the number of tokens to reduce its variance and to keep ratios of responses of different lengths in one numerical range, which the source gives as the reason for the length normalization (Section 4.1).
- The source also defines a token-level variant, GSPO-token, which multiplies a stop-gradient copy of the sequence ratio by a per-token likelihood ratio taken against a stop-gradient denominator, so that the gradient flows through each token's likelihood, and which is numerically identical to GSPO when all tokens of a response share one advantage (Section 4.3); this note is about the sequence-level objective.
