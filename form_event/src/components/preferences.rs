use leptos::prelude::*;

#[component]
pub fn Preferences() -> impl IntoView {
    let email = RwSignal::new(true);
    let sms= RwSignal::new(false);
    let product_updates = RwSignal::new(false);

    let density = RwSignal::new(String::from("comfortable"));
    let timezone = RwSignal::new(String::from("UTC"));

    view! {
        <section class="panel">
            <h2>Preferences</h2>
            <div class="summary">
                <ul>
                    <li>
                        Notifications:
                        {move || {
                            format!(
                                "{} {} {}",
                                email.get().then(|| "email,").unwrap_or_default(),
                                sms.get().then(|| "sms,").unwrap_or_default(),
                                product_updates
                                    .get()
                                    .then(|| "product_updates,")
                                    .unwrap_or_default(),
                            )
                        }}
                    </li>
                    <li>Density: {density}</li>
                    <li>Timezone: {timezone}</li>
                </ul>
            </div>
            <div class="grid">
                <fieldset>
                    <legend>Notifications</legend>
                    <label>
                        <input type="checkbox" bind:checked=email />
                        Email
                    </label>
                    <label>
                        <input type="checkbox" bind:checked=sms />
                        SMS
                    </label>
                    <label>
                        <input type="checkbox" bind:checked=product_updates />
                        Product updates
                    </label>
                </fieldset>
                <fieldset>
                    <legend>Density</legend>
                    <label>
                        <input type="radio" name="density" value="compact" bind:group=density />
                        compact
                    </label>
                    <label>
                        <input type="radio" name="density" value="comfortable" bind:group=density />
                        comfortable
                    </label>
                    <label>
                        <input type="radio" name="density" value="spacious" bind:group=density />
                        spacious
                    </label>
                </fieldset>
                <label>
                    Timezone <select bind:value=timezone>
                        <option value="UTC">UTC</option>
                        <option value="Asia/Seoul">Asia/Seoul</option>
                        <option value="America/New_York">America/New_York</option>
                    </select>
                </label>
            </div>
        </section>

    }
}
