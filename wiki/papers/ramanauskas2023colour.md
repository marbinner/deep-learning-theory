---
type: paper
title: "Colour versus Shape Goal Misgeneralization in Reinforcement Learning: A Case Study"
authors: [Karolis Ramanauskas, Özgür Şimşek]
year: 2023
venue: "Workshop on Attributing Model Behavior at Scale (ATTRIB) at NeurIPS 2023"
arxiv: "2312.03762"
summary: "Studies colour-versus-shape goal misgeneralization in a simplified Procgen Maze, attributes the preference to an arbitrary RGB colour channel, and shows that the random training seed can change the preference and produce outliers."
review: draft
---

## What it shows

- Reproduces the colour-versus-shape goal misgeneralization of [[langosco2022goal]] in a simplified Procgen Maze where the agent is trained to reach a yellow line and tested with a red line versus a yellow gem (Section 2).
- Reports that training 100 agents while varying only the random seed gives agents that prefer the goal object by colour and others that show no preference, and that replacing the red line with a green or blue line changes which agents prefer the line shape over the yellow gem (Section 3.1, Figure 2).
- Reports that, on a black background where the yellow line is visible only in the red and green channels, agents split between preferring the red line and the green line, and that an agent's preference for the green line over the red line predicts its preference for the yellow gem over the red line with an $R^2$ of 0.56 (Section 3.2, Figure 4).
- Reports rare outliers among 512 agents trained on a white line with black backgrounds and differing only in the random seed, including one agent that strongly preferred a white gem over a yellow line while remaining capable (Section 3.3 and Appendix D).

## Limits

- The experiments are in a simplified five-by-five Procgen Maze with redesigned assets and no dead ends; the authors note that the simplified environment might not be diverse enough and that their findings might not transfer to more complex vision-based agents (Sections 2 and 5).
- The regression of green-line preference against yellow-gem preference has an $R^2$ of 0.56, which the authors call reasonably strong but less robust than expected, and they say something else seems to be happening for some agents (Section 3.2).
