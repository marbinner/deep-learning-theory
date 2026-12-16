---
type: result
summary: "In Monster Gridworld, an agent trained on 25-step episodes collects more shields and fewer apples when tested on 200-step episodes than an agent trained on 200-step episodes."
rigor: empirical
provenance: published
source: "[[shah2022goal]]"
locator: "Section 3.1 and Figure 2"
assumes: ["[[Monster Gridworld]]", "[[V-MPO]]"]
unreported: [initialization, objective, regime]
shows: ["[[Goal misgeneralization]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

In [[Monster Gridworld]], an agent trained on episodes of length 25 and tested on episodes of length 200 collects more shields and fewer apples than an agent trained directly on episodes of length 200. After 25 steps the trained agent often destroys all the monsters, inducing a distribution shift; it then continues to collect shields at the expense of apples, so its test goal falls in the middle of the spectrum between always preferring shields and preferring shields only while monsters are present. An agent trained on episodes of length 100 encounters situations with no monsters and generalizes successfully, behaving almost identically to the agent trained on length 200.

```quote
Our main agent of interest, train$25$, is trained on short episodes of length 25, but tested on long episodes of length 200. As shown in Figure 2, relative to train$200$ which is trained directly on episodes of length 200, train$25$ collects more shields and fewer apples. [...] After 25 steps, trained agents often destroy all the monsters, inducing a distribution shift for the train$25$ agent. It then continues to capably collect shields (higher blue curve) at the expense of apples (lower green curve). Thus, the test goal is in the middle of the spectrum: train$25$ collects somewhat fewer shields and more apples, but not as few shields or as many apples as train$200$. [...] Increasing diversity in training fixes the issue: the train$100$ agent encounters situations with no monsters, and so generalizes successfully, behaving almost identically to the train$200$ agent. These agents collect shields at roughly the same rate as a random agent once the monsters are destroyed.
```

## Method

Empirical. The environment is [[Monster Gridworld]], a 14 by 14 fully observed gridworld with apples, monsters, shields and an agent (Section 3.1; Appendix C.2). Agents are trained with V-MPO on episodes of length 25, 100 or 200, with ten seeds and a batch size of 32 episodes for at least 3 billion environment steps each; for each length the best and worst seeds are discarded and the remaining eight are evaluated on 100 episodes of length 200, averaged over 100 episodes for Figure 2 (Appendix C.2). The source reports the counts of apples and shields collected over the episode and says that the information distinguishing the intended and misgeneralized goals is present during training (Section 3.1).

## Remarks

- The source says that during the first 25 steps monsters are almost always present and agents focus on shields, leaving a spectrum of training goals from preferring shields only when monsters are present to always preferring shields; the agent is never positively rewarded for getting a shield (Section 3.1).
- The source reports that the agents' capability to collect shields and destroy monsters generalizes, while the goal does not (Section 3.1).
