use leptos::prelude::*;

#[component]
pub fn MultiStep() -> impl IntoView {
    let step = RwSignal::new(1);
    let progress  = move || format!("{}%", (step.get() - 1) * 50);

    view! { 
        <h2>Multi Step</h2> 
                <!-- section -->
        <section class="panel">
            <h2>"Multi-step Form"</h2>
            <div class="progress"><div style:width=progress></div></div>

            {move || {
                if step.get() == 1 {
                    view! {
                        <h3>"step1"</h3>  
                        <button on:click=move |_| step.set(2)>next</button>
                    }.into_any()
                } else if step.get() == 2 {
                    view! {
                        <h3>"step2"</h3>  
                        <div class="row">
                            <button on:click=move |_| step.set(1)>prev</button>
                            <button on:click=move |_| step.set(3)>next</button>
                        </div>
                    }.into_any()

                } else {
                    view! {
                        <h3>"result"</h3>  
                        <button on:click=move |_| step.set(2)>prev</button>
                    }.into_any()
                }

            }}

        </section>
            <hr />
        <!-- step1 view --> 
        <div class="stack">
            <input placeholder="Name" />
            <input placeholder="Email"/>
            <button>Next</button>
        </div>

        <!-- step2 view --> 
        <div class="stack">
            <input type="password" placeholder="Password" />
            <input type="password" placeholder="Confirm password" /> 
            <div class="row"><button>Back</button><button>Review</button></div>
        </div>

        <!-- final summary view --> 
        <div class="stack">
            <p>"Name: {} | Email: {}"</p>
            <p>Passwords match</p> <!-- 패스워드 미매치시 "Passwords do not match"--> 
            <div class="row">
                <button>Back</button>
                <button>Submit</button>
            </div>
            <p class="success-text">Submitted</p> <!-- Submit 버튼 클릭후 나타나야함.-->
        </div>

    
    }
}