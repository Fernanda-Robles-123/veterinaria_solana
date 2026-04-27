import * as anchor from "@coral-xyz/anchor";

const provider = anchor.AnchorProvider.env();
anchor.setProvider(provider);

const program = anchor.workspace.VeterinariaSolana;

(async () => {
  const mascotaKeypair = anchor.web3.Keypair.generate();
  const citaKeypair = anchor.web3.Keypair.generate();

  console.log("Creando mascota...");

  await program.methods
    .crearMascota("Firulais", "Perro", 3)
    .accounts({
      mascota: mascotaKeypair.publicKey,
      user: provider.wallet.publicKey,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .signers([mascotaKeypair])
    .rpc();

  console.log(" Mascota creada:", mascotaKeypair.publicKey.toString());

  console.log("Creando cita...");

  await program.methods
    .crearCita("2026-05-01", "Vacuna", "Pendiente")
    .accounts({
      cita: citaKeypair.publicKey,
      mascota: mascotaKeypair.publicKey,
      user: provider.wallet.publicKey,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .signers([citaKeypair])
    .rpc();

  console.log(" Cita creada:", citaKeypair.publicKey.toString());

  console.log("Actualizando cita...");

  await program.methods
    .actualizarCita2("Completada") // IMPORTANTE: con _
    .accounts({
      cita: citaKeypair.publicKey,
    })
    .rpc();

  const citaActualizada = await program.account.cita.fetch(
    citaKeypair.publicKey
  );

  console.log(" Cita actualizada:");
  console.log({
    fecha: citaActualizada.fecha,
    motivo: citaActualizada.motivo,
    estado: citaActualizada.estado,
    mascota: citaActualizada.mascota.toString(), // importante
  });

  console.log(" Eliminando cita...");

  await program.methods
    .eliminarCita() // IMPORTANTE: con _
    .accounts({
      cita: citaKeypair.publicKey,
      user: provider.wallet.publicKey,
    })
    .rpc();

  console.log("Cita eliminada");
})();
