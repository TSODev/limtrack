// src/components/mileage/mileage_chart.rs
//
// Graphique kilométrique (leptos-chartistry) : relevés réels, trajectoire idéale du contrat actif
// et projection voyages inclus. Deux rendus d'un même calcul : complet (onglet Kilométrage, axes +
// infobulle) et compact (widget du tableau de bord, sans infobulle — la carte entière y est
// cliquable, un toucher afficherait l'infobulle ET changerait d'onglet).
use crate::api_client::api_get;
use crate::components::ui::{format_date_fr, format_km, get_token};
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use common::{ContractInsurance, ContractLoa, MileageLog, UsageForecast};
use leptos::*;
use leptos_chartistry::*;
use uuid::Uuid;

// Les couleurs servent aussi de sélecteur CSS pour les pointillés (voir style/input.css) :
// chartistry n'expose pas de stroke-dasharray, mais pose `stroke="#RRGGBB"` sur chaque ligne.
const REAL_COLOUR: Colour = Colour::from_rgb(0x63, 0x66, 0xF1); // indigo-500
const IDEAL_COLOUR: Colour = Colour::from_rgb(0x9C, 0xA3, 0xAF); // gray-400
const FORECAST_COLOUR: Colour = Colour::from_rgb(0x8B, 0x5C, 0xF6); // violet-500

const MONTHS_FR: [&str; 12] = [
    "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc.",
];

/// Contrat actif ramené en kilométrage absolu (compteur) : début → plafond.
#[derive(Clone, Copy)]
pub struct ActiveContract {
    pub km_start: i32,
    pub km_end: i32,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
}

impl ActiveContract {
    /// Kilométrage attendu à une date sur la trajectoire idéale (linéaire début → plafond).
    pub fn ideal_km_at(&self, date: NaiveDate) -> f64 {
        let total = (self.end_date - self.start_date).num_days().max(1) as f64;
        let elapsed = (date - self.start_date).num_days().max(0) as f64;
        self.km_start as f64 + (self.km_end - self.km_start) as f64 * (elapsed / total)
    }
}

/// Données complémentaires aux relevés : contrat actif (LOA prioritaire, sinon assurance) et
/// points de la projection voyages inclus.
#[derive(Clone, Default)]
pub struct ChartContext {
    pub contract: Option<ActiveContract>,
    pub forecast: Vec<(NaiveDate, i32)>,
}

/// Une ligne de données = une date commune aux trois séries. `f64::NAN` hors du domaine
/// d'une série (chartistry interrompt la ligne sur un NaN et l'omet de l'infobulle).
#[derive(Clone)]
struct Row {
    x: DateTime<Utc>,
    real: f64,
    ideal: f64,
    forecast: f64,
}

/// Interpolation linéaire sur des points triés par date ; NaN hors de [premier, dernier].
fn interpolate(points: &[(NaiveDate, f64)], at: NaiveDate) -> f64 {
    let (Some(first), Some(last)) = (points.first(), points.last()) else { return f64::NAN };
    if at < first.0 || at > last.0 {
        return f64::NAN;
    }
    for w in points.windows(2) {
        let ((d0, v0), (d1, v1)) = (w[0], w[1]);
        if at >= d0 && at <= d1 {
            let span = (d1 - d0).num_days();
            if span == 0 {
                return v1;
            }
            return v0 + (v1 - v0) * (at - d0).num_days() as f64 / span as f64;
        }
    }
    last.1
}

fn build_rows(entries: &[MileageLog], ctx: &ChartContext, today: NaiveDate) -> Vec<Row> {
    // Relevés triés par date, un seul point par jour (le plus élevé)
    let mut real: Vec<(NaiveDate, f64)> = entries.iter().map(|e| (e.recorded_at, e.value as f64)).collect();
    real.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    real.dedup_by(|next, prev| {
        if next.0 == prev.0 {
            prev.1 = prev.1.max(next.1);
            true
        } else {
            false
        }
    });

    let ideal: Vec<(NaiveDate, f64)> = ctx
        .contract
        .map(|c| vec![(c.start_date, c.km_start as f64), (c.end_date, c.km_end as f64)])
        .unwrap_or_default();

    // Projection : part du dernier relevé connu à aujourd'hui (même convention que le widget)
    let forecast: Vec<(NaiveDate, f64)> = match real.last() {
        Some(&(_, last_km)) if !ctx.forecast.is_empty() => std::iter::once((today, last_km))
            .chain(ctx.forecast.iter().map(|(d, km)| (*d, *km as f64)))
            .collect(),
        _ => Vec::new(),
    };

    let mut dates: Vec<NaiveDate> = real
        .iter()
        .chain(ideal.iter())
        .chain(forecast.iter())
        .map(|(d, _)| *d)
        .collect();
    dates.sort();
    dates.dedup();

    dates
        .into_iter()
        .map(|d| Row {
            x: d.and_hms_opt(0, 0, 0).unwrap().and_utc(),
            real: interpolate(&real, d),
            ideal: interpolate(&ideal, d),
            forecast: interpolate(&forecast, d),
        })
        .collect()
}

// AlignedFloats répartit ses graduations uniformément entre min et max Y sans les arrondir :
// on fournit des bornes telles que (max - min) / (Y_TICKS - 1) tombe sur un pas lisible.
// Le nombre de graduations dépend uniquement de la hauteur fixe du graphique et de font_height
// et du padding (VerticalSpan : hauteur dispo / hauteur de ligne) — à réajuster si l'un change.
const CHART_HEIGHT: f64 = 280.0;
const Y_TICKS: usize = 10;
/// Marge ajoutée au-dessous du km de début et au-dessus du plafond du contrat (part du km autorisé)
const Y_MARGIN_RATIO: f64 = 0.05;

/// Plage Y = limites du contrat (km de début → plafond) ± marge, élargie si les données en
/// sortent (relevés antérieurs au contrat, dépassement projeté) pour ne jamais les couper.
fn nice_y_range(rows: &[Row], contract: Option<ActiveContract>) -> (f64, f64) {
    let values = rows.iter().flat_map(|r| [r.real, r.ideal, r.forecast]).filter(|v| !v.is_nan());
    let (mut lo, mut hi) = values.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v)));
    if let Some(c) = contract {
        lo = lo.min(c.km_start as f64);
        hi = hi.max(c.km_end as f64);
    }
    if !lo.is_finite() {
        return (0.0, 1.0);
    }
    let reference = contract.map(|c| (c.km_end - c.km_start) as f64).unwrap_or(hi - lo);
    let margin = reference * Y_MARGIN_RATIO;
    let (lo, hi) = ((lo - margin).max(0.0), hi + margin);
    // Min arrondi à l'ordre de grandeur du pas (ex. 1 000), pas arrondi au demi-ordre supérieur
    // (ex. 4 500) : le haut de l'axe colle au plafond + marge, au prix de libellés moins ronds
    // (des pas en 1-2-5 laissaient jusqu'à 6 500 km de vide au-dessus du plafond).
    let intervals = (Y_TICKS - 1) as f64;
    let magnitude = 10f64.powf(((hi - lo) / intervals).max(1.0).log10().floor());
    let min = (lo / magnitude).floor() * magnitude;
    let unit = magnitude / 2.0;
    let step = (((hi - min) / intervals) / unit).ceil().max(1.0) * unit;
    (min, min + step * intervals)
}

// Axe X en graduations mensuelles uniquement : avec [Month, Year], chartistry place les débuts
// d'année puis intercale un mois sur N — si N ne divise pas 12, deux libellés peuvent tomber à
// 2 mois d'écart (ex. "nov. 25" / "2026") et se chevaucher, son calcul d'espace supposant un pas
// régulier. Un seul période = échantillonnage régulier ; janvier affiche l'année à la place.
/// Sous cette largeur d'écran, graduations km compactes ("46k") — même seuil que l'infobulle
/// recentrée (style/input.css, 640px = breakpoint `sm` Tailwind).
const COMPACT_AXIS_MAX_WIDTH: f64 = 640.0;

/// Graduation de l'axe km, sans unité (affichée une seule fois au-dessus de l'axe) : chartistry
/// réserve à gauche la largeur du libellé le plus long — "46 000 km" mangeait ~120px sur mobile.
/// Largeur d'écran lue à chaque appel : chartistry regénère les graduations au redimensionnement.
fn format_axis_km(km: f64) -> String {
    if km.is_nan() {
        return "—".to_string();
    }
    let narrow = web_sys::window()
        .and_then(|w| w.inner_width().ok())
        .and_then(|w| w.as_f64())
        .is_some_and(|w| w < COMPACT_AXIS_MAX_WIDTH);
    if !narrow {
        // format_km sans le suffixe " km"
        return format_km(km.round() as i32).trim_end_matches(" km").to_string();
    }
    let thousands = km / 1000.0;
    if (thousands - thousands.round()).abs() < 0.05 {
        format!("{}k", thousands.round() as i64)
    } else {
        format!("{:.1}k", thousands).replace('.', ",")
    }
}

fn format_axis_date(_: Period, dt: &DateTime<Utc>) -> String {
    if dt.month() == 1 {
        dt.year().to_string()
    } else {
        format!("{} {}", MONTHS_FR[dt.month0() as usize], dt.format("%y"))
    }
}

/// Charge contrats + projection d'un véhicule (partagé par l'onglet et le widget).
pub async fn load_chart_context(id: Uuid) -> ChartContext {
    let Some(token) = get_token() else { return ChartContext::default() };
    let base = format!("{}/api/vehicles/{}", crate::config::API_BASE, id);
    let loa = api_get::<Vec<ContractLoa>>(&format!("{base}/contracts/loa"), &token).await.unwrap_or_default();
    let insurance = api_get::<Vec<ContractInsurance>>(&format!("{base}/contracts/insurance"), &token)
        .await
        .unwrap_or_default();
    let forecast = api_get::<UsageForecast>(&format!("{base}/usage-forecast"), &token).await.ok();

    // km_allowed / km_annual_limit sont relatifs à km_start (cf. CLAUDE.md) → plafond absolu
    let contract = loa
        .iter()
        .find(|c| c.status == "active")
        .map(|c| ActiveContract {
            km_start: c.km_start,
            km_end: c.km_start + c.km_allowed,
            start_date: c.start_date,
            end_date: c.end_date,
        })
        .or_else(|| {
            insurance.iter().find(|c| c.status == "active").map(|c| ActiveContract {
                km_start: c.km_start,
                km_end: c.km_start + c.km_annual_limit,
                start_date: c.start_date,
                end_date: c.end_date,
            })
        });

    ChartContext {
        contract,
        forecast: forecast
            .map(|f| f.points.iter().map(|p| (p.date, p.cumulative_km)).collect())
            .unwrap_or_default(),
    }
}

/// Graphique complet de l'onglet Kilométrage : charge lui-même contrats + projection.
#[component]
pub fn MileageChart(vehicle_id: ReadSignal<Option<Uuid>>, entries: ReadSignal<Vec<MileageLog>>) -> impl IntoView {
    let (ctx, set_ctx) = create_signal(ChartContext::default());

    // Recharge contrats + projection à chaque changement de relevés (la projection en dépend) ;
    // `entries` est vidé puis rechargé par MileageList lors d'un changement de véhicule.
    create_effect(move |_| {
        if entries.with(|e| e.is_empty()) {
            return;
        }
        let Some(id) = vehicle_id.get_untracked() else { return };
        spawn_local(async move { set_ctx.set(load_chart_context(id).await) });
    });

    let has_points = move || entries.with(|e| ctx.with(|c| build_rows(e, c, chrono::Local::now().date_naive()).len() > 1));

    view! {
        <Show when=has_points fallback=|| ()>
            <div class="bg-white rounded-xl border border-gray-100 shadow-sm p-3 md:p-6">
                <MileageChartView entries=entries.into() context=ctx.into() />
            </div>
        </Show>
    }
}

/// Rendu du graphique à partir de données déjà chargées. `compact` : widget du tableau de bord —
/// période du contrat actif uniquement, pas d'axes chartistry ni d'infobulle, libellés HTML.
#[component]
pub fn MileageChartView(
    entries: Signal<Vec<MileageLog>>,
    context: Signal<ChartContext>,
    #[prop(optional)] compact: bool,
) -> impl IntoView {
    let today = chrono::Local::now().date_naive();
    let rows = Signal::derive(move || {
        entries.with(|e| {
            context.with(|c| {
                let rows = build_rows(e, c, today);
                match (compact, c.contract) {
                    (true, Some(k)) => {
                        let (from, to) = (k.start_date, k.end_date.max(today));
                        rows.into_iter().filter(|r| (from..=to).contains(&r.x.date_naive())).collect()
                    }
                    _ => rows,
                }
            })
        })
    });
    let y_range = Signal::derive(move || rows.with(|r| nice_y_range(r, context.with(|c| c.contract))));

    let series = move || {
        let (min_y, max_y) = y_range.get();
        Series::new(|r: &Row| r.x)
            .with_y_range(min_y, max_y)
            .line(
                Line::new(|r: &Row| r.ideal)
                    .with_name("Trajectoire idéale")
                    .with_colour(IDEAL_COLOUR)
                    .with_width(1.5)
                    .with_interpolation(Interpolation::Linear),
            )
            .line(
                Line::new(|r: &Row| r.forecast)
                    .with_name("Projection (voyages inclus)")
                    .with_colour(FORECAST_COLOUR)
                    .with_width(1.5)
                    .with_interpolation(Interpolation::Linear),
            )
            .line(
                Line::new(|r: &Row| r.real)
                    .with_name("Réel")
                    .with_colour(REAL_COLOUR)
                    .with_width(if compact { 2.0 } else { 2.5 })
                    .with_interpolation(Interpolation::Linear),
            )
    };

    if compact {
        return view! { <CompactChart rows=rows y_range=y_range context=context series=series /> }.into_view();
    }

    // NaN = série absente à cette date (ex. projection avant aujourd'hui) — chartistry ne la
    // filtre pas de l'infobulle (skip_missing ne voit que les None), on affiche un tiret
    let km_labels = || {
        TickLabels::aligned_floats()
            .with_format(|v: &f64, _| if v.is_nan() { "—".to_string() } else { format_km(v.round() as i32) })
    };
    let axis_km_labels = || TickLabels::aligned_floats().with_format(|v: &f64, _| format_axis_km(*v));

    view! {
        <div class="mileage-chart">
            // mb-3 : le libellé de la graduation du haut est centré sur le bord du SVG et déborde au-dessus
            <p class="text-xs text-gray-400 mb-3">"km"</p>
            {move || view! {
                <Chart
                    aspect_ratio=AspectRatio::from_env_width(CHART_HEIGHT)
                    font_height=12.0
                    font_width=6.0 // largeur moyenne de la police de l'app à 12px (chartistry compte les octets, marge incluse)
                    padding=Padding::sides(4.0, 24.0, 8.0, 4.0) // droite : dernier libellé de date centré sur le bord
                    left=axis_km_labels()
                    bottom=TickLabels::from_generator(
                        Timestamps::from_period(Period::Month).with_format(format_axis_date),
                    )
                    inner=[
                        AxisMarker::bottom_edge().into_inner(),
                        YGridLine::default().into_inner(),
                        XGuideLine::over_data().into_inner(),
                    ]
                    tooltip=Tooltip::new(
                        TooltipPlacement::LeftCursor,
                        TickLabels::from_generator(Timestamps::from_period(Period::Day))
                            .with_format(|d: &DateTime<Utc>, _| format_date_fr(d.date_naive())),
                        km_labels(),
                    )
                    .skip_missing(true)
                    series=series()
                    data=rows
                />
            }}
            <div class="flex justify-center mt-2">
                <ChartLegend context=context />
            </div>
        </div>
    }
    .into_view()
}

const COMPACT_HEIGHT: f64 = 120.0;

/// Version widget : courbes seules (hauteur réduite), bornes km au-dessus/au-dessous, dates
/// de début / fin de la période et légende en HTML — les graduations chartistry
/// dépendent de la hauteur (cf. Y_TICKS) et seraient illisibles à cette taille.
#[component]
fn CompactChart<S, F>(
    rows: Signal<Vec<Row>>,
    y_range: Signal<(f64, f64)>,
    context: Signal<ChartContext>,
    series: F,
) -> impl IntoView
where
    F: Fn() -> S + 'static,
    S: Into<Series<Row, DateTime<Utc>, f64>>,
{
    let first_date = move || rows.with(|r| r.first().map(|r| format_date_fr(r.x.date_naive())));
    let last_date = move || rows.with(|r| r.last().map(|r| format_date_fr(r.x.date_naive())));

    view! {
        <div class="mileage-chart space-y-1">
            <p class="text-xs text-gray-400">{move || format_km(y_range.get().1.round() as i32)}</p>
            {move || view! {
                <Chart
                    aspect_ratio=AspectRatio::from_env_width(COMPACT_HEIGHT)
                    padding=Padding::sides(4.0, 4.0, 4.0, 4.0)
                    inner=[AxisMarker::bottom_edge().into_inner()]
                    series=series().into()
                    data=rows
                />
            }}
            <p class="text-xs text-gray-400">{move || format_km(y_range.get().0.round() as i32)}</p>

            // Bornes réelles de la période affichée (pas de "aujourd'hui" centré : il ne tombe
            // presque jamais au milieu de l'axe)
            <div class="flex items-center justify-between text-xs text-gray-400">
                <span>{first_date}</span>
                <span>{last_date}</span>
            </div>

            <ChartLegend context=context />
        </div>
    }
}

/// Légende HTML commune aux deux rendus. La légende chartistry n'est pas utilisée : sa zone a
/// une hauteur fixe d'une ligne et une largeur limitée à la zone de tracé, en `overflow: auto` —
/// tronquée à droite sur mobile (contenu ~270px dans ~200px), alors qu'ici le flex-wrap passe à
/// la ligne.
#[component]
fn ChartLegend(context: Signal<ChartContext>) -> impl IntoView {
    let has_contract = move || context.with(|c| c.contract.is_some());
    let has_forecast = move || context.with(|c| !c.forecast.is_empty());

    view! {
        <Show when=has_contract fallback=|| ()>
            <div class="flex items-center gap-x-4 gap-y-1 text-xs text-gray-400 flex-wrap">
                <div class="flex items-center gap-1.5">
                    <svg width="16" height="8" xmlns="http://www.w3.org/2000/svg">
                        <line x1="0" y1="4" x2="16" y2="4" stroke="#6366F1" stroke-width="2" stroke-linecap="round"/>
                    </svg>
                    "Réel"
                </div>
                <div class="flex items-center gap-1.5">
                    <svg width="16" height="8" xmlns="http://www.w3.org/2000/svg">
                        <line x1="0" y1="4" x2="16" y2="4" stroke="#9CA3AF" stroke-width="1.5" stroke-dasharray="6 4"/>
                    </svg>
                    "Trajectoire idéale"
                </div>
                <Show when=has_forecast fallback=|| ()>
                    <div class="flex items-center gap-1.5">
                        <svg width="16" height="8" xmlns="http://www.w3.org/2000/svg">
                            <line x1="0" y1="4" x2="16" y2="4" stroke="#8B5CF6" stroke-width="1.5" stroke-dasharray="2 4"/>
                        </svg>
                        "Projection (voyages inclus)"
                    </div>
                </Show>
            </div>
        </Show>
    }
}
