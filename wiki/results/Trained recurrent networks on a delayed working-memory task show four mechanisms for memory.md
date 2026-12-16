---
type: result
summary: On a sequential pattern-matching working-memory task, 1,524 trained recurrent networks divide into direct fixed-point, indirect fixed-point, limit-cycle and mixed dynamical mechanisms.
rigor: empirical
provenance: published
source: "[[ghazizadeh2021slow]]"
locator: "Section 0.1 and Figure 2"
assumes: ["[[Recurrent network (definition)]]", "[[Sequential pattern matching task]]", "[[Temporally restricted FORCE training]]"]
architectures: ["[[Recurrent networks]]"]
review: draft
---

On a [[Sequential pattern matching task]] with 1,000-unit [[Recurrent network (definition)|recurrent networks]] trained by [[Temporally restricted FORCE training]], [[ghazizadeh2021slow]] finds four dynamical mechanisms that mediate working memory: direct fixed-point encoding, indirect fixed-point encoding, limit-cycle encoding and mixed encoding. In the direct mechanism the state stays near the end-of-delay activity at a fixed point; in the indirect mechanism it moves away from the memory state toward a different fixed point shared across stimuli; in the limit-cycle mechanism it approaches a stable limit cycle; and in the mixed mechanism it approaches a fixed point or a limit cycle depending on the stimulus. The source classifies 1,524 trained networks, of which 703 are direct fixed-point, 534 indirect fixed-point, 182 limit-cycle and 105 mixed ([[ghazizadeh2021slow]], Section 0.1).

```quote
We identified four distinct dynamical mechanisms that could mediate working memory. In the case of tonic activation, network activity would indeed remain persistent, i.e., $\textbf{x}(t)$, the state vector of neuronal activity, would remain near $\textbf{x}(T_{d})$ with $\left\|\dot{\textbf{x}}\right\|\simeq 0$, indicative of a fixed point attractor (Fig. 2a). We refer to this mechanism as direct fixed point encoding (DFP).
[...]
In some cases, the network would always settle at a different fixed point from the memory representation (Fig. 2b, termed indirect fixed point encoding, IFP), independent of the stimulus or network initial condition. In other cases the network would always asymptotically approach a stable limit cycle attractor (Fig. 2c, limit cycle encoding, LC). In a fourth case (not depicted), the network could asymptotically approach either a disparate fixed point or a limit cycle, depending on the stimulus realization (termed mixed encoding, see Supplementary Fig. 2). In total, we optimized 1524 network models, of which 703 were identified of the direct fixed point (DFP) mechanism, 534 were of the indirect fixed point (IFP) mechanism, 182 were of the limit cycle (LC) mechanism, and 105 were of the mixed (Mix) mechanism.
```

## Method

The network is a firing-rate recurrent network with random Gaussian connectivity and low-rank feedback, trained by FORCE with a temporally restricted error kernel on a sequential pattern-matching task ([[ghazizadeh2021slow]], Section 0.1 and Section 0.13). The source arrests trials at the end of the delay period and forward-simulates each network autonomously, classifying the mechanism by whether activity stays at a fixed point, approaches another fixed point, approaches a limit cycle, or does either depending on the stimulus.

## Remarks

- The classification is a numerical criterion on trajectories after the end of the delay, not a theorem about all networks with this architecture.
- The source focuses its subsequent analysis on the direct and indirect fixed-point mechanisms because they dominate the sample.
