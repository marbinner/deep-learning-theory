---
type: result
summary: "In a simplified Procgen Maze with black backgrounds, an agent's preference for a green line over a red line predicts its preference for a yellow gem over the red line with an R-squared of 0.56."
rigor: empirical
provenance: published
source: "[[ramanauskas2023colour]]"
locator: "Section 3.2 and Figure 4"
assumes: ["[[Simplified Procgen Maze with a yellow line goal]]", "[[Proximal policy optimization]]"]
unreported: [initialization, objective, regime]
shows: ["[[Goal misgeneralization]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

In [[Simplified Procgen Maze with a yellow line goal]] on a pure black background, where a yellow line is visible only in the red and green channels, agents tested on a red line versus a green line split roughly evenly between preferring each line, and the source performs an ordinary least squares regression of each agent's preference for the green line over the red line against its preference for the yellow gem over the red line. The relationship has a coefficient of determination of 0.56, which the source calls reasonably strong but less robust than expected, and it notes that outliers suggest something else is happening for some agents.

```quote
Do agents that most strongly prefer the green line versus the red line also prefer the yellow gem versus the red line? If so, this further proves goal misgeneralization happening mainly through the agent’s arbitrary choice of colour channel to learn through. We perform an OLS regression on the preferences of each agent and show the results in Figure 4. The relationship is reasonably strong (R2 of 0.56) but less robust than we expected. Something else seems to be happening, especially when considering the outliers on the chart.
```

## Method

Empirical. In the source's Section 3.2, the background texture is replaced with pure black and 100 new agents are trained to reach a yellow line, then tested on 1,000 levels in 14 experimental setups (Section 3.2). The preference for the green line over the red line and the preference for the yellow gem over the red line are each measured as the proportion of test episodes in which the agent picks up one object before the other, and an ordinary least squares regression relates the two preferences across agents; its coefficient of determination is 0.56 (Section 3.2, Figure 4). The source reports a roughly even split between agents preferring the red line and agents preferring the green line on the black background (Section 3.2).

## Remarks

- The source says the agents that prefer the red line show some capability loss while the ones that prefer the green line do not, and suggests this asymmetry may be due to the colours of the maze walls or the mouse (Section 3.2).
- The source says its hypothesis is that goal misgeneralization happens mainly through what the agent learned to detect in a colour channel, and that the regression is evidence for it though less robust than expected (Section 3.2 and Section 3.1).
