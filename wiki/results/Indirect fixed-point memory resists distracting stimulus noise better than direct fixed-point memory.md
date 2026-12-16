---
type: result
summary: When noise is added to the first stimulus, indirect fixed-point and limit-cycle networks keep the correct representation better than direct fixed-point networks, which break down into wrong memory fixed points.
rigor: empirical
provenance: published
source: "[[ghazizadeh2021slow]]"
locator: "Section 0.4 and Figure 5c"
assumes: ["[[Recurrent network (definition)]]", "[[Sequential pattern matching task]]", "[[Temporally restricted FORCE training]]"]
architectures: ["[[Recurrent networks]]"]
uses: ["[[Fixed point]]", "[[Basin of attraction]]"]
review: draft
---

When uncorrelated noise of varying variance is added to the first stimulus in the sequential pattern-matching task, networks with indirect fixed-point or limit-cycle encoding tolerate noise variances an order of magnitude larger than the stimulus variance, whereas direct fixed-point networks break down after modest perturbation. The source attributes the fragility of direct fixed-point encoding to the noise moving the trajectory into the [[Basin of attraction]] of an incorrect memory fixed point ([[ghazizadeh2021slow]], Section 0.4 and Figure 5c).

```quote
To assay other functional aspects of these mechanisms, we examined how performance of our networks would tolerate the presence of a distracting noise added to the actual stimulus. Here, we found a counterintuitive functional advantage of ‘forgetting,’ relative to the DFP mechanism. We specifically added uncorrelated noise of differing variance to the first of the two sequential stimuli and examined deterioration from the nominal ‘correct’ neural representation at trial conclusion. For values of noise variance that are less than the stimulus variance (vertical dotted line Fig. 5c) IFC (and indeed LC) encoding are highly robust to perturbations, and indeed variances in excess of an order of magnitude greater than the stimulus can be tolerated. In stark contrast, DFP encoding is highly fragile with respect to distracting noise, with rapid and near-complete breakdown of the correct neural representation after modest perturbation (Fig. 5c). To understand this mechanism we carefully studied the trajectories in low-dimensional space in the presence of distracting noise (Supplementary Fig. 4), from which we ascertained that the distracting noise was essentially placing the trajectory in an erroneous basin of attraction, i.e., causing an incorrect memory fixed point to be induced.
```

## Method

The source adds uncorrelated noise of differing variance to the first of the two sequential stimuli and measures the deviation from the nominal correct post-delay neural representation at trial conclusion, across its trained networks, over a range of noise variances ([[ghazizadeh2021slow]], Section 0.4, Figure 5c). It then examines low-dimensional trajectories under noise for the direct fixed-point networks (Supplementary Fig. 4).

## Remarks

- The result is a comparison among the mechanisms found in this task; it does not say that direct fixed-point memory is always fragile on every task.
- The source frames the advantage of indirect encoding as a tradeoff: it forgets under longer delays but resists noise because its memory does not depend on separate attractors that can absorb a noisy trajectory.
