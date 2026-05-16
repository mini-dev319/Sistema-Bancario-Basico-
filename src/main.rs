#[allow(dead_code)]
#[allow(unused_mut)]
struct EstadoDoCliente {
    nome: String,
    idade: i32,
    vip: bool,
    saldo: f64,
    ultimo_deposito_data: i32,
    ultimo_deposito_quantidade: f64,
    primeiro_deposito_data: i32,
    primeiro_deposito_quantidade: f64,
}

fn adicionar_dinheiro_conta(dinheiro_entrando:f64, dinheiro_antigo:f64) -> f64{
return dinheiro_entrando + dinheiro_antigo;
}

fn subtrair_dinheiro_conta(dinheiro_tirado:f64, dinheiro_antigo:f64) -> f64 {
return dinheiro_antigo - dinheiro_tirado;
}

fn main() {
    // Adicionamos 'mut' para poder alterar o status depois
    let mut cliente = EstadoDoCliente { 
        nome: String::from("Josefino Salmeira Santos"),
        idade: 32,
        vip: false,
        saldo: 6029.37, // Aumentei o saldo para testar a lógica
        ultimo_deposito_data: 12012025,
        ultimo_deposito_quantidade: 29.37,
        primeiro_deposito_data: 09122016,
        primeiro_deposito_quantidade: 1000.0,
    };

    // Lógica de Upgrade de conta
    if cliente.saldo > 5000.0 || cliente.idade > 60 {
        cliente.vip = true;
    }

    println!("Sistema bancário");
    
    // Usando o IF para decidir o que mostrar
    let status_vip = if cliente.vip { "é VIP!" } else { "não é VIP." };

    println!("Senhor {}, seu saldo é R$ {:.2} e você {}.", cliente.nome, cliente.saldo, status_vip);
    let mut saldo_adicionado = adicionar_dinheiro_conta(200.0, cliente.saldo);
    cliente.saldo = saldo_adicionado;


    println!("{}, você tem {} na sua conta.", cliente.nome, cliente.saldo);
    let mut saldo_adicionado = subtrair_dinheiro_conta(900.0, cliente.saldo);
    cliente.saldo = saldo_adicionado;

    
    println!("Vamos descontar do seu saldo por causa do VIP");
    println!("{}, você tem {} na sua conta.", cliente.nome, cliente.saldo);
    }