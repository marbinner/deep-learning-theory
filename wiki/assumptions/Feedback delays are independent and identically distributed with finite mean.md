---
type: assumption
summary: Episode feedback is delayed by positive, independent, identically distributed delays with finite expectation.
axis: target
source: "[[howson2021optimism]]"
locator: "Assumption 2"
about: ["[[Credit assignment with delayed rewards]]"]
review: draft
---

In an episodic Markov decision process, the feedback from episode $k$ is revealed to the learner at episode $k+\tau$, where $\tau$ is the random delay between playing the episode and receiving its feedback. The delays are positive, independent and identically distributed random variables with finite expectation, $\mathbb{E}[\tau]<\infty$.

```quote
Under stochastic delays, the feedback from an episode does not return to the base algorithm immediately after the interaction. Instead, it returns at some unknown time in the future, $k+\tau_{k}$. Here, $\tau_{k}$ denotes the random delay between the agent playing the $k^{\text{th}}$ episode and the base algorithm receiving the corresponding feedback. [...] The delays are positive, independent and identically distributed random variables with a finite expected value, $\mathbb{E}[\tau_{k}]<\infty$.
```

> [!notation]
> - $\tau$ — the random delay of episode feedback.

## Remarks

- The delay is a delay in receiving an episode's feedback, not a run of irrelevant decisions between an action and its reward: the episode's states, actions and rewards are still observed together once the feedback arrives ([[howson2021optimism]], Section 3).
- The assumption allows unbounded delays and does not require an a-priori maximum, unlike the explicit maximum delay assumed in some earlier analyses that the source contrasts with its approach ([[howson2021optimism]], Section 1.1).
