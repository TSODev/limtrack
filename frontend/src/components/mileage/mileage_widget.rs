// src/components/mileage/mileage_widget.rs
use crate::api_client::api_get;
use crate::components::mileage::mileage_chart::{load_chart_context, ChartContext, MileageChartView};
use crate::components::ui::{format_date_fr, format_km, get_token};
use common::MileageLog;
use leptos::*;
use uuid::Uuid;

#[derive(Clone)]
struct WidgetData {
    entries: Vec<MileageLog>,
    context: ChartContext,
}

#[component]
pub fn MileageWidget(vehicle_id: ReadSignal<Option<Uuid>>, on_navigate: Callback<()>) -> impl IntoView {
    let (data, set_data) = create_signal(Option::<WidgetData>::None);
    let (loading, set_loading) = create_signal(false);

    create_effect(move |_| {
        if let Some(id) = vehicle_id.get() {
            set_data.set(None);
            set_loading.set(true);
            spawn_local(async move {
                let Some(token) = get_token() else { return };

                let entries =
                    api_get::<Vec<MileageLog>>(&format!("{}/api/vehicles/{}/mileage", crate::config::API_BASE, id), &token)
                        .await
                        .unwrap_or_default();
                let context = load_chart_context(id).await;

                set_data.set(Some(WidgetData { entries, context }));
                set_loading.set(false);
            });
        }
    });

    let entries = Signal::derive(move || data.with(|d| d.as_ref().map(|d| d.entries.clone()).unwrap_or_default()));
    let context = Signal::derive(move || data.with(|d| d.as_ref().map(|d| d.context.clone()).unwrap_or_default()));

    view! {
        // Toute la carte navigue vers l'onglet ; le bouton du titre reste pour le clavier
        // (son clic remonte jusqu'ici, d'où l'absence de on:click propre)
        <div class="bg-white rounded-xl border border-gray-100 shadow-sm p-4 md:p-6 flex flex-col gap-3 md:gap-4 cursor-pointer hover:border-indigo-200 hover:shadow-md transition duration-150" on:click=move |_| on_navigate.call(())>
            <button
                class="flex items-center gap-1 text-sm font-semibold text-gray-700 uppercase tracking-wide hover:text-indigo-600 transition-colors duration-150 text-left"
            >
                "Kilométrage"
                <svg class="h-3.5 w-3.5 opacity-50" fill="none" viewBox="0 0 24 24" stroke-width="2" stroke="currentColor">
                    <path stroke-linecap="round" stroke-linejoin="round" d="M8.25 4.5l7.5 7.5-7.5 7.5" />
                </svg>
            </button>

            <Show when=move || loading.get() fallback=|| ()>
                <p class="text-xs text-gray-400 animate-pulse">"Chargement..."</p>
            </Show>

            <Show when=move || !loading.get() fallback=|| ()>
                {move || {
                    let Some(d) = data.get() else { return view! { <div /> }.into_view(); };

                    let Some(last) = d.entries.first().cloned() else {
                        return view! {
                            <p class="text-xs text-gray-400 italic">
                                "Aucun relevé — rendez-vous dans l'onglet Kilométrage."
                            </p>
                        }.into_view();
                    };

                    // Position du dernier relevé vs trajectoire idéale du contrat actif
                    let is_over_ideal = d.context.contract.map(|c| last.value as f64 > c.ideal_km_at(last.recorded_at));
                    let show_chart = d.entries.len() > 1 || d.context.contract.is_some();

                    view! {
                        <div class="space-y-3 md:space-y-4">
                            // Valeur principale
                            <div>
                                <p class="text-2xl md:text-3xl font-extrabold text-gray-900 tracking-tight">
                                    {format_km(last.value)}
                                </p>
                                <p class="text-xs text-gray-400 mt-1">
                                    "Relevé du "{format_date_fr(last.recorded_at)}
                                </p>
                            </div>

                            {show_chart.then(|| view! {
                                <MileageChartView entries=entries context=context compact=true />
                            })}

                            {is_over_ideal.map(|over| view! {
                                <div class=format!(
                                    "flex items-center gap-1.5 text-xs font-medium px-2.5 py-1.5 rounded-lg {}",
                                    if over { "bg-amber-50 text-amber-700" } else { "bg-green-50 text-green-700" }
                                )>
                                    {if over {
                                        "⚠ Au-dessus de la trajectoire idéale"
                                    } else {
                                        "✓ En dessous de la trajectoire idéale"
                                    }}
                                </div>
                            })}
                        </div>
                    }.into_view()
                }}
            </Show>
        </div>
    }
}
