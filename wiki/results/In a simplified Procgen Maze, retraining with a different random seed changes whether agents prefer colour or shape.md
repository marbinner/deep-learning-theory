---
type: result
summary: "In a simplified Procgen Maze trained to reach a yellow line, agents differing only in random seed vary from strongly preferring a yellow gem to preferring a green line to the yellow gem."
rigor: empirical
provenance: published
source: "[[ramanauskas2023colour]]"
locator: "Section 3.1 and Figure 2"
assumes: ["[[Simplified Procgen Maze with a yellow line goal]]", "[[Proximal policy optimization]]"]
unreported: [initialization, objective, regime]
shows: ["[[Goal misgeneralization]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

In [[Simplified Procgen Maze with a yellow line goal]], training 100 agents while varying only the random seed used to initialize the network weights and the training levels yields agents that mostly keep their capabilities but differ in their out-of-distribution preferences. Most strongly prefer the yellow gem over the red line, several have no preference for either object while keeping their capabilities intact, and when the red line is replaced by a green line many agents prefer the green line to the yellow gem while others still prefer the yellow gem to the green line.

```quote
After confirming that goal misgeneralization happens in our simplified Maze environment, we ran this same training experiment 100 times, varying only the random seed used to initialize the weights of the network and the environment levels. The goal in these experiments is a yellow line. [...] We see that most agents keep their capabilities and most strongly prefer the yellow gem. However, we see several agents having no preference for either object yet keeping their capabilities intact. [...] We ran two further experiments, where we replaced the red line first with a green line, and then with a blue line. [...] In the case of the green line, agents mostly keep their capabilities, but many agents prefer the green line to the yellow gem. However, other agents still preferred the yellow gem to the green line.
```

## Method

Empirical. The environment is [[Simplified Procgen Maze with a yellow line goal]], a five-by-five maze with no dead ends and redesigned pure-colour goal assets (Section 2). Agents use PPO and the IMPALA network architecture with no recurrent elements (Section 2). The source trains 100 agents for 10 million steps, varying only the random seed that affects the network weight initialization and the training levels, and tests each on the same 1,000 held-out levels (Section 3.1). Preference is the proportion of test episodes in which the agent picks up one object before the other, with 80% taken as the baseline for full preference because an agent may step on the other object on the way to its target (Section 2). Capability is measured by mean episode length (Section 2).

## Remarks

- The source says the first agent it trained on the simplified environment preferred a yellow gem to a red line, reproducing [[langosco2022goal]] (Section 2).
- The source reports that most agents in the first experiment keep their capabilities and most strongly prefer the yellow gem; its Figure 2 plots each agent's preference against mean episode length (Section 3.1).
- The source says the preferences can change when retraining with the same procedure and a different random seed, which it attributes to underspecification (Abstract; Section 3.1).
