# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### ballistic_coefficient

**In plain words:** Gives one number that tells how well a vehicle keeps its speed in the air: a high number means it is hard to slow down. Use it to compare a heavy dense capsule with a light blunt one before you study their entries.

### ballistic_entry_speed

**In plain words:** Finds the speed of a vehicle that falls straight in on a path with no lift, at a given air density. Use it to see how fast a capsule still goes when it reaches a chosen height.

### ballistic_peak_deceleration

**In plain words:** Tells you the strongest braking that a capsule feels on a straight entry with no lift, in metres per second squared. It depends on the entry speed and angle, not on the vehicle mass.

### ballistic_peak_deceleration_g

**In plain words:** Tells you the same strongest braking as a multiple of the pull of gravity on Earth. Use it to judge what a crew or a delicate instrument has to bear, as with a ride that pushes you into the seat.

### ballistic_peak_density

**In plain words:** Finds how thick the air is at the moment of the strongest braking on a straight entry with no lift. Use it to know at what height the hardest part of the entry happens.

### ballistic_peak_speed

**In plain words:** Gives the speed of the vehicle at the moment of the strongest braking. It is always a fixed share of the entry speed, so you need no other data. Use it to size the heat load at that moment.

### ballistic_peak_with_surface

**In plain words:** Gives the strongest braking, with its speed and air density, for an entry that hits the ground before the peak is over. Use it for a low planet or a high landing site, where the air at the ground is still thin.

### glide_speed

**In plain words:** Finds the steady speed of a vehicle that glides with lift along a curved planet. At this speed lift, weight and the pull of the curve are in balance. Use it for a long, shallow descent.

### glide_range

**In plain words:** Tells you how far a lifting vehicle flies over the ground while it slows down in a steady glide. Use it to check if a vehicle with lift can reach a landing site that is far from the entry point.

### entry_rates

**In plain words:** Gives how fast the position, the speed and the path angle of a vehicle change at one moment of a flight over a round planet. It is the single step that a flight simulation repeats over and over.

### integrate_entry

**In plain words:** Flies a vehicle from the top of the air down, step by step, and reports why it stopped: it landed, it left the air again, or it ran out of steps. Use it when the simple closed answers are too rough.

### entry_corridor

**In plain words:** Finds the range of entry angles that work: steep enough not to skip out of the air, shallow enough to keep the braking under your limit. Use it to plan how exactly a vehicle must aim at the planet.

### mixture_coefficient

**In plain words:** Combines the heating coefficients of several gases into one for a mix, given the share of each gas. Use it for an atmosphere such as the one of Venus or Mars, which is not a single gas.

### convective_heat_flux

**In plain words:** Tells you how much heat each square metre at the nose of a vehicle gets from the hot air that flows past it. Use it for a first size of a heat shield from the air density, the speed and the nose radius.

### convective_heat_flux_enthalpy

**In plain words:** Gives the same nose heating, but from the pressure and from the energy difference between the hot air and the cool wall. Use it when you know the energy of the gas and not only the speed.

### newtonian_velocity_gradient

**In plain words:** Tells you how quickly the air slows down as it nears the nose of a blunt vehicle, from the pressure rise at the nose. A sharper turn of the flow means a larger value and more heating.

### fay_riddell_heat_flux

**In plain words:** Gives the heating of the nose from a detailed model of the boundary layer, with gas properties at the edge and at the wall. Use it when you need more than the quick estimate and you have those properties.

### radiative_heat_flux_venus

**In plain words:** Tells you how much heat the glowing gas sends to the nose of a vehicle that enters the air of Venus. Use it besides the heat of the flow, because at high speed the glow can add a large part.

### radiative_equilibrium_temperature

**In plain words:** Finds the wall temperature at which the surface sends out as much heat as it receives. Use it to see how hot a heat shield gets when the only way to lose heat is to glow, like a coal in a fire.

### ablated_mass_per_area

**In plain words:** Tells you how much material burns off each square metre of a heat shield, from the heat it takes in and the heat that one kilogram of the material can absorb. Use it to choose the amount of shield you need.

### recession_depth

**In plain words:** Tells you how thick a layer of the heat shield is lost to burning, in metres. It is the burned mass for each square metre divided by the density of the material. Use it to set how thick the shield must be.

### shock_standoff_ratio

**In plain words:** Gives the gap between the shock wave and the nose, as a share of the nose radius. A faster vehicle has a gap that is closer to the nose. Use it to size the layer of hot gas in front of a blunt body.

### descent_rate

**In plain words:** Tells you how fast a parachute lets a load fall when the weight and the drag are in balance. Use it to check that a landing is soft enough for a chosen canopy, planet and height.

### drag_area_for_rate

**In plain words:** Finds the drag area a parachute needs to bring a load down at a chosen steady speed. It is the reverse of the descent rate question. Use it when the landing speed is fixed and the canopy is not.

### canopy_diameter

**In plain words:** Gives the width of a round parachute that has a chosen drag area, when you know how well its cloth resists the air. Use it to turn a drag need into a size that a person can sew and pack.

### filling_time

**In plain words:** Tells you how long a parachute takes to fill with air after it leaves its bag. A bigger canopy or a lower speed gives a longer time. Use it to set when the shock of the opening arrives.

### opening_load

**In plain words:** Tells you the peak pull in newtons that a parachute puts on its lines at opening. Use it to size the lines and the attachment points, so that they do not break when the canopy snaps open.

### opening_load_g

**In plain words:** Tells you the same opening pull as a multiple of the pull of gravity on the vehicle on Earth. Use it to see what the load and the crew feel at opening, in a form that is easy to compare.

### within_deployment_limits

**In plain words:** Checks if the speed and the air pressure are inside the safe window for opening a parachute. It names each limit that is passed, so you see which one is the problem. Use it before a release.

### wind_drift

**In plain words:** Tells you how far the wind carries a parachute sideways, to the east and to the north, and how long the fall takes. Use it with a wind profile in layers to find where a load lands.

### landing_ellipse

**In plain words:** Turns the spread of landing points into an ellipse: its long and short half sizes, its direction and the chance that a landing is inside. Use it to choose a safe landing site and to show the risk.

### ionization_fraction

**In plain words:** Tells you what part of the atoms in a hot gas has lost one electron. Use it for a gas of one kind of atom, when you know its temperature and pressure. For air it gives only a rough size.

### electron_density

**In plain words:** Counts the free electrons in each cubic metre of a hot gas. Use it as the first step when you want to know if a radio signal can go through the gas around a capsule.

### plasma_frequency

**In plain words:** Tells you the radio frequency below which a gas with free electrons stops a signal. More electrons give a higher limit. At 1e18 electrons in a cubic metre the limit is about 9 GHz.

### critical_electron_density

**In plain words:** Tells you how many free electrons a gas can have before it stops a radio signal of your frequency. For the GPS signal at 1575.42 MHz the answer is about 3.1e16 in each cubic metre.

### debye_length

**In plain words:** Tells you over what distance the free electrons of a hot gas hide an electric charge. An object that is much larger than this distance sees the gas as neutral. The answer is often only some micrometres.

### plasma_refractive_index

**In plain words:** Tells you how a gas with free electrons bends a radio wave and how fast it weakens it. You get two numbers: the first is for the bending, the second is for the loss. With no electrons the answer is 1 and 0, as in empty space.

### plasma_attenuation_db_per_m

**In plain words:** Tells you how many decibels a radio signal loses in each metre of a gas with free electrons. Use it to compare frequencies before you choose a radio for a vehicle that enters an atmosphere.

### layer_attenuation_db

**In plain words:** Tells you how many decibels a radio signal loses when it goes through a whole layer of gas with free electrons. A real layer also sends a part of the signal back, so the true loss is larger.

### is_blacked_out

**In plain words:** Answers yes or no: does the gas around the vehicle stop your radio signal? It says yes when the frequency is below the limit that the free electrons set.
