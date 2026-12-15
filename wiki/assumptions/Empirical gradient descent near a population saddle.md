---
type: assumption
summary: A fixed finite sample gives every gradient step a small persistent perturbation near a strict saddle of the population risk.
assumes: ["[[Independent examples from a finite law]]", "[[Smooth individual losses near the start]]", "[[A population saddle excited by sampling]]", "[[Gradient descent (definition)]]", "[[Fixed parameter dimension as the sample grows]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

Use [[Independent examples from a finite law|independent samples from a finite law]] and [[Smooth individual losses near the start|smooth individual losses near the start]]. Write $R(\theta)$ for the [[Population risk|population risk]] of the corresponding predictor and $\hat R(\theta)$ for its sample average. Run [[Gradient descent (definition)|gradient descent]] on that **same** sample average from $\theta_0$, without a penalty, with constant $\eta>0$. Fix any continuation of the update rule outside the neighborhood.

Start at [[A population saddle excited by sampling|a population saddle excited by sampling]]. Keep the parameter dimension $p$, start, law, loss and step size fixed as $n$ grows. Take $\eta\lambda_{\max}(J)<2$ and put $\rho=1+\eta\kappa$.

> [!notation]
> - $\rho$ — fastest growth factor per step of the linearized population update.

## Remarks

Only a local smoothness condition is needed. On finite support a ReLU network with every initial preactivation separated from zero has a neighborhood with constant activation signs. The condition on the step size keeps all directions of positive curvature linearly stable.
