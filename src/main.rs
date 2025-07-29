use::std::{thread, time::Duration, sync::Arc, rc::Rc};

// os thread // std::thread

fn basic_thread_example() {
    println!("----Basic Thread Example----");
    let mut handles = vec![];
    for i in 0..3 {
        let handle = thread::spawn(move || {
            println!("Thread is strating");
            thread::sleep(Duration::from_millis(50 * i));
            println!("Thread {} is done", i);
            i * 2
        });
        handles.push(handle);
    }
    println!("Threads spawned waiting for them to finish");
    for (i, handle) in handles.into_iter().enumerate() {
        let result = handle.join().unwrap();
        println!("Joined Threads {} which return {}", i, result);
    }
    println!("All Threads Finished");
}

// 2. Async /Await using {`tokio` runtime example }

async fn basic_async_example () {
    println!("\n---Basic Async/Await (tokio) Example---");
    let mut handles = vec![];
    for i in 0..3 {
        // tokio::spawn starts a new task managed by runtime
        // async move creates an async block that captures its environment
        let handle = tokio::spawn(async move {
            println!("Async task {}  starting  ...", i);
            tokio::time::sleep(Duration::from_millis(50 * i)).await;
            println!("Async task {} is Finished", i);
            i * 2
        });
        handles.push(handle);
    }
    println!("Async Tasks spawned waiting for them to finish...");

    // Wait for all tasks by awaiting their joinhandles
    for (i, handle) in handles.into_iter().enumerate() {
        let result = handle.await.unwrap();
        println!("Joined Async Task {} which return {}", i , result);
    } 
    println!("All Async tasks finished");

}

// 3. fearless concurrency 
fn fearless_concurrency_example() {
    println!("\n--- Fearless Concurrency Example---");
    // let data_rc = Rc::new(String::from("shared?"));
    // let mut handles_rc = vec![];
    // for i in 0..2 {
    //     let data_clone = Rc::clone(&data_rc);
    //     let handle = thread::spawn(move || {
    //         println!("Thread {} sees RC data: {}", i , data_clone);
    //     });
    //     handles_rc.push(handle);
    // }
    // for handle in handles_rc{handle.join().unwrap()}

    let data_arc = Arc::new(String::from("truely shared"));
    let mut handle_arc = vec![];
    for i in 0..2 {
        // Arc::clone creates a new pointer to the same data and increments the atomic count
        let data_clone = Arc::clone(&data_arc);
        let handle = thread::spawn(move || {
            println!("Thread {} sees Arc data: {}",  i , data_clone);
            // to mutate, Arc<Mutex<T>> or Arc<RwLock<T>> is needed
        });
        handle_arc.push(handle);
    }
    for handle in handle_arc {handle.join().unwrap()};

    println!("Arc Example finished Successfully");

    println!("Compiler prevents data races for non-send/sync types!")
}



#[tokio::main]
async fn main() {
    // basic_thread_example();
    // basic_async_example().await;
    fearless_concurrency_example();
}
